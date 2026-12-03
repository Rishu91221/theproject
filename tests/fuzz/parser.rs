#[test]
fn fuzz_command_envelope_no_panic() {
    use platform_control_plane::task::composer::CommandEnvelope;

    let env = CommandEnvelope::new(
        "device-1",
        "camera",
        serde_json::json!({ "op": "start" }),
    );
    let bytes = env.to_bytes();
    assert!(!bytes.is_empty());
    assert!(env.validate().is_ok());
}

#[test]
fn fuzz_handshake_versions_no_panic() {
    use platform_control_plane::device::handshake::negotiate;

    for versions in [vec![], vec![0], vec![-1], vec![100], vec![3, 100]] {
        let _ = negotiate(&versions);
    }
}
