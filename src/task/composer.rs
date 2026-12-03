use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandEnvelope {
    pub command_id: String,
    pub device_id: String,
    pub capability_id: String,
    pub input: serde_json::Value,
    pub expires_at: i64,
}

impl CommandEnvelope {
    pub fn new(device_id: &str, capability_id: &str, input: serde_json::Value) -> Self {
        Self {
            command_id: uuid::Uuid::new_v4().to_string(),
            device_id: device_id.to_string(),
            capability_id: capability_id.to_string(),
            input,
            expires_at: chrono::Utc::now().timestamp() + 300,
        }
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        serde_json::to_vec(self).unwrap_or_default()
    }

    pub fn is_expired(&self) -> bool {
        chrono::Utc::now().timestamp() > self.expires_at
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.command_id.is_empty() {
            return Err("command_id required".into());
        }
        if self.device_id.is_empty() {
            return Err("device_id required".into());
        }
        if self.capability_id.is_empty() {
            return Err("capability_id required".into());
        }
        if self.is_expired() {
            return Err("command expired".into());
        }
        Ok(())
    }
}
