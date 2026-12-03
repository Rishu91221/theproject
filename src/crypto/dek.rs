use rand::RngCore;

pub fn generate_dek() -> Vec<u8> {
    let mut dek = vec![0u8; 32];
    rand::thread_rng().fill_bytes(&mut dek);
    dek
}

/// Minimal wrapping: XOR with the KEK. In production, replace with HSM/KMS.
pub fn wrap_dek(dek: &[u8], kek: &[u8]) -> Vec<u8> {
    if kek.is_empty() {
        return dek.to_vec();
    }
    dek.iter()
        .zip(kek.iter().cycle())
        .map(|(a, b)| a ^ b)
        .collect()
}

pub fn unwrap_dek(wrapped: &[u8], kek: &[u8]) -> Vec<u8> {
    if kek.is_empty() {
        return wrapped.to_vec();
    }
    wrapped
        .iter()
        .zip(kek.iter().cycle())
        .map(|(a, b)| a ^ b)
        .collect()
}

pub fn rotate_wrapping(old_kek: &[u8], new_kek: &[u8], wrapped: &[u8]) -> Vec<u8> {
    let plain = unwrap_dek(wrapped, old_kek);
    wrap_dek(&plain, new_kek)
}
