pub mod chunk;
pub mod integrity;
pub mod s3;

#[derive(Debug, Clone)]
pub struct ChunkSession {
    pub id: String,
    pub device_id: String,
    pub data_type: String,
    pub total_size: u64,
    pub received_size: u64,
    pub compressed: bool,
    pub status: String,
}

impl ChunkSession {
    pub fn new(device_id: &str, data_type: &str, total: u64) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            device_id: device_id.to_string(),
            data_type: data_type.to_string(),
            total_size: total,
            received_size: 0,
            compressed: false,
            status: "open".to_string(),
        }
    }

    pub fn is_complete(&self) -> bool {
        self.received_size == self.total_size
    }

    pub fn progress_pct(&self) -> f64 {
        if self.total_size == 0 {
            return 100.0;
        }
        (self.received_size as f64 / self.total_size as f64) * 100.0
    }
}
