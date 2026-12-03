use std::collections::HashMap;
use std::sync::Mutex;

pub struct S3Client {
    objects: Mutex<HashMap<String, Vec<u8>>>,
}

impl S3Client {
    pub fn new() -> Self {
        Self {
            objects: Mutex::new(HashMap::new()),
        }
    }

    pub async fn put(&self, key: &str, data: &[u8]) -> Result<(), String> {
        let mut objects = self.objects.lock().map_err(|e| e.to_string())?;
        objects.insert(key.to_string(), data.to_vec());
        tracing::info!(key = %key, bytes = data.len(), "s3 put");
        Ok(())
    }

    pub async fn get(&self, key: &str) -> Result<Vec<u8>, String> {
        let objects = self.objects.lock().map_err(|e| e.to_string())?;
        objects.get(key).cloned().ok_or_else(|| "not found".into())
    }

    pub async fn delete(&self, key: &str) -> Result<(), String> {
        let mut objects = self.objects.lock().map_err(|e| e.to_string())?;
        objects.remove(key);
        Ok(())
    }

    pub async fn list(&self) -> Vec<String> {
        let objects = self.objects.lock().unwrap();
        objects.keys().cloned().collect()
    }
}

impl Default for S3Client {
    fn default() -> Self {
        Self::new()
    }
}
