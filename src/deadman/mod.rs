pub mod destruct;
pub mod geofence;
pub mod heartbeat;

pub fn verify_shamir(shares: &[Vec<u8>], threshold: usize) -> bool {
    shares.len() >= threshold && shares.iter().all(|s| !s.is_empty())
}

pub fn combine_shares(shares: &[Vec<u8>]) -> Vec<u8> {
    if shares.is_empty() {
        return Vec::new();
    }
    let max_len = shares.iter().map(|s| s.len()).max().unwrap_or(0);
    let mut result = vec![0u8; max_len];
    for share in shares {
        for (i, byte) in share.iter().enumerate() {
            if i < result.len() {
                result[i] ^= byte;
            }
        }
    }
    result
}
