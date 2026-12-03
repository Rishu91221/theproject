use sha2::{Digest, Sha256};

pub fn verify_proof(root: &[u8], proof: &[Vec<u8>], leaf: &[u8]) -> bool {
    if root.is_empty() || leaf.is_empty() {
        return false;
    }
    let mut current = Sha256::digest(leaf).to_vec();

    for sibling in proof {
        let mut concat = Vec::with_capacity(64);
        if current <= *sibling {
            concat.extend_from_slice(&current);
            concat.extend_from_slice(sibling);
        } else {
            concat.extend_from_slice(sibling);
            concat.extend_from_slice(&current);
        }
        current = Sha256::digest(&concat).to_vec();
    }

    current == root
}
