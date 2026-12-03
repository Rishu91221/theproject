use sha2::{Digest, Sha256};

#[derive(Debug)]
pub struct ProcessedResult {
    pub device_id: String,
    pub command_id: String,
    pub status: String,
    pub payload: Vec<u8>,
    pub sha256: String,
}

pub fn process_result(device_id: &str, command_id: &str, status: &str, payload: &[u8]) -> ProcessedResult {
    let sha256 = hex::encode(Sha256::digest(payload));
    tracing::info!(
        device_id = %device_id,
        command_id = %command_id,
        status = %status,
        size = payload.len(),
        sha256 = %sha256,
        "result processed"
    );
    ProcessedResult {
        device_id: device_id.to_string(),
        command_id: command_id.to_string(),
        status: status.to_string(),
        payload: payload.to_vec(),
        sha256,
    }
}

pub fn validate_result(result: &ProcessedResult) -> bool {
    if result.payload.is_empty() {
        return false;
    }
    if result.sha256.len() != 64 {
        return false;
    }
    matches!(result.status.as_str(), "ok" | "error" | "partial")
}
