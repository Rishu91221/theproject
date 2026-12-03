#[test]
fn test_ratchet_chain_progression() {
    use platform_control_plane::crypto::ratchet::ChainKey;

    let ck = ChainKey::new(vec![1u8; 32]);
    let (next1, mk1) = ck.next();
    assert_eq!(mk1.len(), 32);
    assert_eq!(next1.len(), 32);
    assert_ne!(mk1, next1);

    let ck2 = ChainKey::new(next1.clone());
    let (next2, mk2) = ck2.next();
    assert_ne!(mk1, mk2);
    assert_ne!(next1, next2);
}

#[test]
fn test_ratchet_state_encryption() {
    use platform_control_plane::crypto::ratchet_state::{encrypt_state, decrypt_state};

    let key = [42u8; 32];
    let state = b"test ratchet state";

    let encrypted = encrypt_state(&key, state).expect("encrypt");
    assert_ne!(encrypted, state);

    let decrypted = decrypt_state(&key, &encrypted).expect("decrypt");
    assert_eq!(decrypted, state);
}
