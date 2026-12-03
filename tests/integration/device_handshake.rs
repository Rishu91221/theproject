#[tokio::test]
async fn test_handshake_negotiation() {
    use platform_control_plane::device::handshake::{negotiate, PROTOCOL_MAX};

    assert_eq!(negotiate(&[3, 4]), Some(4));
    assert_eq!(negotiate(&[3]), Some(3));
    assert_eq!(negotiate(&[1, 2]), None);
    assert_eq!(negotiate(&[4, 5]), Some(4));
    assert_eq!(negotiate(&[PROTOCOL_MAX]), Some(PROTOCOL_MAX));
}

#[test]
fn test_capabilities_validation() {
    use platform_control_plane::device::handshake::validate_capabilities;

    assert!(validate_capabilities(&["camera".into(), "mic".into()]));
    assert!(!validate_capabilities(&vec!["x".into(); 65]));
    assert!(!validate_capabilities(&["x".repeat(65)]));
}
