use std::collections::HashMap;
use std::sync::Mutex;

pub struct ScyllaClient {
    loot: Mutex<HashMap<String, Vec<(String, u64)>>>,
}

impl ScyllaClient {
    pub fn new() -> Self {
        Self {
            loot: Mutex::new(HashMap::new()),
        }
    }

    pub async fn insert_loot(&self, device_id: &str, data_type: &str, size: u64) {
        let mut loot = self.loot.lock().unwrap();
        loot.entry(device_id.to_string())
            .or_insert_with(Vec::new)
            .push((data_type.to_string(), size));
    }

    pub async fn list_loot(&self, device_id: &str) -> Vec<(String, u64)> {
        let loot = self.loot.lock().unwrap();
        loot.get(device_id).cloned().unwrap_or_default()
    }

    pub async fn total_size(&self, device_id: &str) -> u64 {
        self.list_loot(device_id).await.iter().map(|(_, s)| s).sum()
    }
}

impl Default for ScyllaClient {
    fn default() -> Self {
        Self::new()
    }
}
