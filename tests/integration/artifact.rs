#[test]
fn test_chunk_append_and_integrity() {
    use platform_control_plane::artifact::{ChunkSession, chunk, integrity};

    let mut session = ChunkSession::new("dev1", "screenshot", 1024);

    let chunk1 = vec![0u8; 512];
    chunk::append_chunk(&mut session, &chunk1).expect("append chunk1");
    assert_eq!(session.received_size, 512);
    assert!(!session.is_complete());

    let chunk2 = vec![1u8; 512];
    chunk::append_chunk(&mut session, &chunk2).expect("append chunk2");
    assert_eq!(session.received_size, 1024);
    assert!(session.is_complete());

    let overflow = chunk::append_chunk(&mut session, &[0u8; 1]);
    assert!(overflow.is_err());
}

#[test]
fn test_sha256_integrity() {
    use platform_control_plane::artifact::integrity;

    let data = b"hello world";
    let hash = integrity::sha256(data);
    assert_eq!(hash.len(), 64);
    assert!(integrity::verify(&hash, data));
    assert!(!integrity::verify(&hash, b"tampered"));
}
