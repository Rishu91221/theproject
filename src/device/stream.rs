use tokio::sync::broadcast;

#[derive(Debug, Clone)]
pub struct StreamFrame {
    pub device_id: String,
    pub stream_type: String,
    pub seq: u64,
    pub timestamp: i64,
    pub payload: Vec<u8>,
}

pub struct StreamHub {
    tx: broadcast::Sender<StreamFrame>,
}

impl StreamHub {
    pub fn new(capacity: usize) -> Self {
        let (tx, _) = broadcast::channel(capacity);
        Self { tx }
    }

    pub fn publish(&self, frame: StreamFrame) {
        let _ = self.tx.send(frame);
    }

    pub fn subscribe(&self) -> broadcast::Receiver<StreamFrame> {
        self.tx.subscribe()
    }
}

impl Default for StreamHub {
    fn default() -> Self {
        Self::new(1024)
    }
}

pub fn classify_frame(stream_type: &str) -> bool {
    matches!(stream_type, "camera" | "mic" | "screen" | "clipboard" | "notification")
}
