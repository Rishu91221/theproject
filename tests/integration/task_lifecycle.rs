#[test]
fn test_task_state_transitions() {
    use platform_control_plane::task::{TaskState, can_transition};

    assert!(can_transition(TaskState::Created, TaskState::Queued));
    assert!(can_transition(TaskState::Queued, TaskState::Delivered));
    assert!(can_transition(TaskState::Delivered, TaskState::Acked));
    assert!(can_transition(TaskState::Acked, TaskState::Completed));

    assert!(!can_transition(TaskState::Completed, TaskState::Queued));
    assert!(!can_transition(TaskState::Cancelled, TaskState::Delivered));
}

#[test]
fn test_backoff_progression() {
    use platform_control_plane::task::retry::{backoff_seconds, should_retry, MAX_ATTEMPTS};

    assert_eq!(backoff_seconds(0), 0);
    assert_eq!(backoff_seconds(1), 1);
    assert_eq!(backoff_seconds(3), 4);
    assert_eq!(backoff_seconds(5), 16);
    assert_eq!(backoff_seconds(10), 16);

    assert!(should_retry(0));
    assert!(!should_retry(MAX_ATTEMPTS));
}
