#[test]
fn test_merkle_root_deterministic() {
    use platform_control_plane::audit::merkle::merkle_root;

    let leaves = vec![
        b"event1".to_vec(),
        b"event2".to_vec(),
        b"event3".to_vec(),
        b"event4".to_vec(),
    ];

    let root1 = merkle_root(&leaves);
    let root2 = merkle_root(&leaves);
    assert_eq!(root1, root2);
    assert_eq!(root1.len(), 32);
}

#[test]
fn test_merkle_proof_verification() {
    use platform_control_plane::audit::merkle::{merkle_root, build_proof};
    use platform_control_plane::audit::verify::verify_proof;

    let leaves = vec![
        b"event1".to_vec(),
        b"event2".to_vec(),
        b"event3".to_vec(),
    ];

    let root = merkle_root(&leaves);
    let proof = build_proof(&leaves, 1);
    assert!(verify_proof(&root, &proof, &leaves[1]));
}
