pub mod dek;
pub mod pqxdh;
pub mod ratchet;
pub mod ratchet_state;
pub mod session;

pub trait KeyProvider: Send + Sync {
    fn get_dek(&self, device_id: &str) -> Result<Vec<u8>, String>;
    fn wrap_dek(&self, dek: &[u8], device_id: &str) -> Result<Vec<u8>, String>;
    fn unwrap_dek(&self, wrapped: &[u8], device_id: &str) -> Result<Vec<u8>, String>;
}

pub struct InMemoryKeyProvider {
    keys: std::sync::Mutex<std::collections::HashMap<String, Vec<u8>>>,
    kek: Vec<u8>,
}

impl InMemoryKeyProvider {
    pub fn new(kek: Vec<u8>) -> Self {
        Self {
            keys: std::sync::Mutex::new(std::collections::HashMap::new()),
            kek,
        }
    }
}

impl KeyProvider for InMemoryKeyProvider {
    fn get_dek(&self, device_id: &str) -> Result<Vec<u8>, String> {
        let keys = self.keys.lock().map_err(|e| e.to_string())?;
        keys.get(device_id).cloned().ok_or_else(|| "dek not found".into())
    }

    fn wrap_dek(&self, dek: &[u8], device_id: &str) -> Result<Vec<u8>, String> {
        let wrapped = dek::wrap_dek(dek, &self.kek);
        let mut keys = self.keys.lock().map_err(|e| e.to_string())?;
        keys.insert(device_id.to_string(), dek.to_vec());
        Ok(wrapped)
    }

    fn unwrap_dek(&self, wrapped: &[u8], _device_id: &str) -> Result<Vec<u8>, String> {
        Ok(dek::unwrap_dek(wrapped, &self.kek))
    }
}
