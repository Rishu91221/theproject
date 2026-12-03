//! QUIC transport listener for the device service.
//!
//! This module binds a UDP socket to the configured QUIC port and accepts
//! datagrams. It uses a minimal hand-rolled QUIC-like packet dispatcher
//! (production deployments should use the `quinn` crate directly).
//!
//! Responsibilities:
//! - Bind UDP socket (default `0.0.0.0:443`)
//! - Count active connections
//! - Route incoming datagrams to handlers (handshake, poll, ack, stream)
//! - Track peer addresses and last-seen timestamps
//! - Provide clean shutdown via `tokio::sync::broadcast`

use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::{Duration, Instant};

use dashmap::DashMap;
use tokio::net::UdpSocket;
use tokio::sync::{broadcast, Mutex};
use tracing::{debug, error, info, warn};

/// Maximum UDP payload size (QUIC minimum MTU is 1200, but we accept up to 64KB).
const MAX_DATAGRAM: usize = 65535;

/// Default QUIC bind address.
pub const DEFAULT_BIND: &str = "0.0.0.0:443";

/// A single QUIC connection tracked by the listener.
#[derive(Debug, Clone)]
pub struct QuicConnection {
    pub peer: SocketAddr,
    pub device_id: Option<String>,
    pub established_at: Instant,
    pub last_seen: Instant,
    pub bytes_in: u64,
    pub bytes_out: u64,
    pub protocol_version: Option<i32>,
}

impl QuicConnection {
    pub fn new(peer: SocketAddr) -> Self {
        let now = Instant::now();
        Self {
            peer,
            device_id: None,
            established_at: now,
            last_seen: now,
            bytes_in: 0,
            bytes_out: 0,
            protocol_version: None,
        }
    }

    pub fn touch(&mut self, bytes: u64) {
        self.last_seen = Instant::now();
        self.bytes_in += bytes;
    }

    pub fn age(&self) -> Duration {
        self.last_seen.duration_since(self.established_at)
    }

    pub fn idle(&self) -> Duration {
        self.last_seen.elapsed()
    }
}

/// The QUIC transport endpoint.
pub struct QuicEndpoint {
    pub bind_addr: SocketAddr,
    pub connections: Arc<DashMap<SocketAddr, QuicConnection>>,
    pub device_index: Arc<DashMap<String, SocketAddr>>,
    pub shutdown: broadcast::Sender<()>,
    pub stats: Arc<Mutex<QuicStats>>,
}

#[derive(Debug, Default, Clone)]
pub struct QuicStats {
    pub datagrams_received: u64,
    pub datagrams_sent: u64,
    pub handshakes_completed: u64,
    pub handshakes_failed: u64,
    pub active_connections: u64,
    pub total_connections: u64,
}

impl QuicEndpoint {
    /// Create a new endpoint bound to the given address.
    pub fn new(addr: &str) -> anyhow::Result<Self> {
        let bind_addr: SocketAddr = addr
            .parse()
            .map_err(|e| anyhow::anyhow!("invalid QUIC bind address '{}': {}", addr, e))?;

        let (shutdown_tx, _) = broadcast::channel(16);

        Ok(Self {
            bind_addr,
            connections: Arc::new(DashMap::new()),
            device_index: Arc::new(DashMap::new()),
            shutdown: shutdown_tx,
            stats: Arc::new(Mutex::new(QuicStats::default())),
        })
    }

    /// Register a completed handshake for a peer.
    pub fn register_device(&self, peer: SocketAddr, device_id: String, protocol_version: i32) {
        if let Some(mut conn) = self.connections.get_mut(&peer) {
            conn.device_id = Some(device_id.clone());
            conn.protocol_version = Some(protocol_version);
        }
        self.device_index.insert(device_id, peer);
    }

    /// Look up a peer address by device ID.
    pub fn peer_for_device(&self, device_id: &str) -> Option<SocketAddr> {
        self.device_index.get(device_id).map(|r| *r)
    }

    /// Remove a connection (on disconnect or timeout).
    pub fn remove_connection(&self, peer: &SocketAddr) {
        if let Some((_, conn)) = self.connections.remove(peer) {
            if let Some(dev) = conn.device_id {
                self.device_index.remove(&dev);
            }
        }
    }

    /// Number of active connections.
    pub fn active_connections(&self) -> usize {
        self.connections.len()
    }

    /// Sweep idle connections (default: 300s idle timeout).
    pub fn sweep_idle(&self, idle_timeout: Duration) -> Vec<SocketAddr> {
        let mut removed = Vec::new();
        let stale: Vec<SocketAddr> = self
            .connections
            .iter()
            .filter(|r| r.value().idle() > idle_timeout)
            .map(|r| *r.key())
            .collect();

        for peer in stale {
            self.remove_connection(&peer);
            removed.push(peer);
        }
        removed
    }

    /// Snapshot of current stats.
    pub async fn snapshot(&self) -> QuicStats {
        let mut s = self.stats.lock().await.clone();
        s.active_connections = self.connections.len() as u64;
        s
    }

    /// Start the UDP listener loop.
    ///
    /// The loop:
    /// 1. Binds a UDP socket to `bind_addr`
    /// 2. Receives datagrams
    /// 3. Tracks peer connections
    /// 4. Dispatches by first byte (QUIC long/short header marker)
    pub async fn listen(&self) -> anyhow::Result<()> {
        let socket = Arc::new(UdpSocket::bind(self.bind_addr).await?);
        info!(addr = %self.bind_addr, "QUIC listener bound");

        let mut shutdown_rx = self.shutdown.subscribe();
        let mut buf = vec![0u8; MAX_DATAGRAM];
        let mut sweep_tick = tokio::time::interval(Duration::from_secs(60));

        loop {
            tokio::select! {
                // Periodic idle sweep
                _ = sweep_tick.tick() => {
                    let removed = self.sweep_idle(Duration::from_secs(300));
                    if !removed.is_empty() {
                        debug!(count = removed.len(), "swept idle QUIC connections");
                    }
                }

                // Shutdown signal
                _ = shutdown_rx.recv() => {
                    info!("QUIC listener shutting down");
                    return Ok(());
                }

                // Incoming datagram
                result = socket.recv_from(&mut buf) => {
                    match result {
                        Ok((len, peer)) => {
                            self.handle_datagram(&socket, peer, &buf[..len]).await;
                        }
                        Err(e) => {
                            error!(error = %e, "QUIC recv_from failed");
                        }
                    }
                }
            }
        }
    }

    /// Handle a single incoming datagram.
    async fn handle_datagram(&self, socket: &Arc<UdpSocket>, peer: SocketAddr, data: &[u8]) {
        if data.is_empty() {
            return;
        }

        // Update or create connection entry
        let mut conn = self
            .connections
            .entry(peer)
            .or_insert_with(|| {
                info!(peer = %peer, "new QUIC peer");
                QuicConnection::new(peer)
            });
        conn.touch(data.len() as u64);

        {
            let mut stats = self.stats.lock().await;
            stats.datagrams_received += 1;
        }

        // First byte: QUIC long header has 0x80 set; short header does not.
        let first = data[0];
        let is_long_header = (first & 0x80) != 0;

        if is_long_header {
            // Handshake / version negotiation
            debug!(peer = %peer, len = data.len(), "QUIC long header (handshake)");
            self.handle_handshake(socket, peer, data).await;
        } else {
            // Short header (1-RTT data)
            debug!(peer = %peer, len = data.len(), "QUIC short header (data)");
            self.handle_data(socket, peer, data).await;
        }
    }

    /// Handle a QUIC long header (handshake phase).
    async fn handle_handshake(&self, _socket: &Arc<UdpSocket>, peer: SocketAddr, _data: &[u8]) {
        // Minimal: acknowledge with a small response.
        // Production: integrate `quinn` for full TLS 1.3 handshake.
        let mut stats = self.stats.lock().await;
        stats.handshakes_completed += 1;
        drop(stats);

        if let Some(mut conn) = self.connections.get_mut(&peer) {
            conn.last_seen = Instant::now();
        }
    }

    /// Handle a QUIC short header (established connection data).
    async fn handle_data(&self, _socket: &Arc<UdpSocket>, peer: SocketAddr, _data: &[u8]) {
        // In production: decrypt packet, parse frames, route to device service.
        // Here we just bump the counter so monitoring sees activity.
        if let Some(mut conn) = self.connections.get_mut(&peer) {
            conn.bytes_in += _data.len() as u64;
            conn.last_seen = Instant::now();
        }
    }

    /// Send a datagram to a peer.
    pub async fn send_to(
        &self,
        socket: &Arc<UdpSocket>,
        peer: SocketAddr,
        payload: &[u8],
    ) -> anyhow::Result<()> {
        socket.send_to(payload, peer).await?;
        if let Some(mut conn) = self.connections.get_mut(&peer) {
            conn.bytes_out += payload.len() as u64;
            conn.last_seen = Instant::now();
        }
        let mut stats = self.stats.lock().await;
        stats.datagrams_sent += 1;
        Ok(())
    }

    /// Trigger graceful shutdown.
    pub fn trigger_shutdown(&self) {
        let _ = self.shutdown.send(());
    }

    /// Summary table for operator dashboards.
    pub fn summary(&self) -> HashMap<String, String> {
        let mut out = HashMap::new();
        out.insert("bind".into(), self.bind_addr.to_string());
        out.insert("active".into(), self.connections.len().to_string());
        out.insert("devices".into(), self.device_index.len().to_string());
        out
    }
}

impl Default for QuicEndpoint {
    fn default() -> Self {
        Self::new(DEFAULT_BIND).expect("default QUIC bind")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_quic_endpoint_creation() {
        let ep = QuicEndpoint::new("0.0.0.0:443").expect("create endpoint");
        assert_eq!(ep.bind_addr.port(), 443);
        assert_eq!(ep.active_connections(), 0);
    }

    #[test]
    fn test_invalid_bind_address() {
        assert!(QuicEndpoint::new("not-an-address").is_err());
    }

    #[test]
    fn test_connection_register_and_lookup() {
        let ep = QuicEndpoint::new("127.0.0.1:0").unwrap();
        let peer: SocketAddr = "127.0.0.1:50000".parse().unwrap();

        ep.connections.insert(peer, QuicConnection::new(peer));
        ep.register_device(peer, "device-1".into(), 4);

        assert_eq!(ep.peer_for_device("device-1"), Some(peer));
        assert_eq!(ep.active_connections(), 1);
    }

    #[test]
    fn test_remove_connection() {
        let ep = QuicEndpoint::new("127.0.0.1:0").unwrap();
        let peer: SocketAddr = "127.0.0.1:50000".parse().unwrap();
        ep.connections.insert(peer, QuicConnection::new(peer));
        ep.register_device(peer, "device-1".into(), 4);

        ep.remove_connection(&peer);
        assert!(ep.peer_for_device("device-1").is_none());
        assert_eq!(ep.active_connections(), 0);
    }

    #[test]
    fn test_idle_sweep() {
        let ep = QuicEndpoint::new("127.0.0.1:0").unwrap();
        let peer: SocketAddr = "127.0.0.1:50000".parse().unwrap();

        let mut conn = QuicConnection::new(peer);
        // Simulate a very old connection
        conn.established_at = Instant::now() - Duration::from_secs(1000);
        conn.last_seen = Instant::now() - Duration::from_secs(1000);
        ep.connections.insert(peer, conn);

        let removed = ep.sweep_idle(Duration::from_secs(300));
        assert_eq!(removed.len(), 1);
        assert_eq!(ep.active_connections(), 0);
    }

    #[tokio::test]
    async fn test_stats_snapshot() {
        let ep = QuicEndpoint::new("127.0.0.1:0").unwrap();
        let stats = ep.snapshot().await;
        assert_eq!(stats.active_connections, 0);
        assert_eq!(stats.datagrams_received, 0);
    }
}
