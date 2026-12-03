pub const PROTOCOL_MIN: i32 = 3;
pub const PROTOCOL_MAX: i32 = 4;

pub fn negotiate(client_versions: &[i32]) -> Option<i32> {
    let supported: Vec<i32> = (PROTOCOL_MIN..=PROTOCOL_MAX).collect();
    let mutual: Vec<i32> = client_versions
        .iter()
        .filter(|v| supported.contains(v))
        .copied()
        .collect();
    mutual.iter().max().copied()
}

pub fn validate_capabilities(caps: &[String]) -> bool {
    caps.len() <= 64 && caps.iter().all(|c| c.len() <= 64)
}

pub struct HandshakeResponse {
    pub protocol_version: i32,
    pub beacon_interval: u64,
    pub server_capabilities: Vec<String>,
    pub jitter_pct: f64,
}

pub fn build_response(negotiated: i32, beacon: u64) -> HandshakeResponse {
    HandshakeResponse {
        protocol_version: negotiated,
        beacon_interval: beacon,
        server_capabilities: vec![
            "command_result".into(),
            "chunked_report".into(),
            "compression".into(),
            "deadman".into(),
            "ratchet".into(),
            "sealed_sender".into(),
            "batch".into(),
        ],
        jitter_pct: 0.4,
    }
}
