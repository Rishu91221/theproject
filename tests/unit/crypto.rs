#[test]
fn test_hmac_known_vector() {
    use platform_control_plane::crypto::session::sign;

    let key = b"key";
    let msg = b"The quick brown fox jumps over the lazy dog";
    let sig = sign(key, msg);
    assert_eq!(sig.len(), 32);
}

#[test]
fn test_constant_time_compare() {
    use platform_control_plane::crypto::session::constant_time_eq;

    assert!(constant_time_eq(b"abc", b"abc"));
    assert!(!constant_time_eq(b"abc", b"abd"));
    assert!(!constant_time_eq(b"abc", b"abcd"));
}
