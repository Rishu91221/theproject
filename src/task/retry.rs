pub const MAX_ATTEMPTS: u32 = 5;

pub fn backoff_seconds(attempt: u32) -> u64 {
    if attempt == 0 {
        return 0;
    }
    let base = 1u64 << (attempt - 1).min(4);
    base.min(16)
}

pub fn should_retry(attempt: u32) -> bool {
    attempt < MAX_ATTEMPTS
}

pub fn total_backoff(attempts: u32) -> u64 {
    (0..attempts).map(backoff_seconds).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_backoff_progression() {
        assert_eq!(backoff_seconds(0), 0);
        assert_eq!(backoff_seconds(1), 1);
        assert_eq!(backoff_seconds(2), 2);
        assert_eq!(backoff_seconds(3), 4);
        assert_eq!(backoff_seconds(4), 8);
        assert_eq!(backoff_seconds(5), 16);
        assert_eq!(backoff_seconds(10), 16);
    }

    #[test]
    fn test_should_retry() {
        assert!(should_retry(0));
        assert!(should_retry(4));
        assert!(!should_retry(5));
    }
}
