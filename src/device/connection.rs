use dashmap::DashMap;
use std::sync::Arc;
use chrono::{DateTime, Utc};

#[derive(Debug, Clone)]
pub struct DeviceConnection {
    pub device_id: String,
    pub last_seen: DateTime<Utc>,
    pub remote_addr: String,
    pub protocol_version: i32,
}

pub struct ConnectionRegistry {
    connections: DashMap<String, Arc<DeviceConnection>>,
}

impl ConnectionRegistry {
    pub fn new() -> Self {
        Self {
            connections: DashMap::new(),
        }
    }

    pub fn register(&self, device_id: String, remote_addr: String, protocol_version: i32) {
        let conn = Arc::new(DeviceConnection {
            device_id: device_id.clone(),
            last_seen: Utc::now(),
            remote_addr,
            protocol_version,
        });
        self.connections.insert(device_id, conn);
    }

    pub fn get(&self, device_id: &str) -> Option<Arc<DeviceConnection>> {
        self.connections.get(device_id).map(|r| r.clone())
    }

    pub fn touch(&self, device_id: &str) {
        if let Some(mut entry) = self.connections.get_mut(device_id) {
            if let Some(conn) = Arc::get_mut(&mut entry) {
                conn.last_seen = Utc::now();
            }
        }
    }

    pub fn remove(&self, device_id: &str) -> Option<Arc<DeviceConnection>> {
        self.connections.remove(device_id).map(|(_, v)| v)
    }

    pub fn count(&self) -> usize {
        self.connections.len()
    }

    pub fn all_device_ids(&self) -> Vec<String> {
        self.connections.iter().map(|r| r.key().clone()).collect()
    }
}

impl Default for ConnectionRegistry {
    fn default() -> Self {
        Self::new()
    }
}
