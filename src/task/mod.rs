pub mod composer;
pub mod expiry;
pub mod lease;
pub mod priority;
pub mod retry;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskState {
    Created,
    Queued,
    Delivered,
    Acked,
    Completed,
    Failed,
    Cancelled,
}

impl TaskState {
    pub fn as_str(&self) -> &'static str {
        match self {
            TaskState::Created => "created",
            TaskState::Queued => "queued",
            TaskState::Delivered => "delivered",
            TaskState::Acked => "acked",
            TaskState::Completed => "completed",
            TaskState::Failed => "failed",
            TaskState::Cancelled => "cancelled",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "created" => Some(TaskState::Created),
            "queued" => Some(TaskState::Queued),
            "delivered" => Some(TaskState::Delivered),
            "acked" => Some(TaskState::Acked),
            "completed" => Some(TaskState::Completed),
            "failed" => Some(TaskState::Failed),
            "cancelled" => Some(TaskState::Cancelled),
            _ => None,
        }
    }

    pub fn is_terminal(&self) -> bool {
        matches!(self, TaskState::Completed | TaskState::Failed | TaskState::Cancelled)
    }
}

#[derive(Debug, Clone)]
pub struct Task {
    pub id: String,
    pub device_id: String,
    pub capability_id: String,
    pub state: TaskState,
    pub attempt: u32,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

pub fn can_transition(from: TaskState, to: TaskState) -> bool {
    use TaskState::*;
    matches!(
        (from, to),
        (Created, Queued)
            | (Queued, Delivered)
            | (Queued, Cancelled)
            | (Delivered, Acked)
            | (Delivered, Failed)
            | (Delivered, Queued)
            | (Acked, Completed)
            | (Acked, Failed)
    )
}
