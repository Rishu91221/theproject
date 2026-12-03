#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Priority {
    Urgent = 0,
    High = 2,
    Normal = 5,
    Low = 10,
}

impl Priority {
    pub fn from_u8(v: u8) -> Self {
        match v {
            0..=1 => Priority::Urgent,
            2..=4 => Priority::High,
            5..=7 => Priority::Normal,
            _ => Priority::Low,
        }
    }

    pub fn as_u8(&self) -> u8 {
        *self as u8
    }
}

pub fn nats_subject(device_id: &str, priority: Priority) -> String {
    match priority {
        Priority::Urgent => format!("device.{}.commands.urgent", device_id),
        Priority::High => format!("device.{}.commands.high", device_id),
        Priority::Normal => format!("device.{}.commands.normal", device_id),
        Priority::Low => format!("device.{}.commands.low", device_id),
    }
}

pub fn queue_depth_limit(priority: Priority) -> usize {
    match priority {
        Priority::Urgent => 1000,
        Priority::High => 500,
        Priority::Normal => 200,
        Priority::Low => 50,
    }
}
