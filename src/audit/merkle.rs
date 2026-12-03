use sha2::{Digest, Sha256};

pub fn merkle_root(leaves: &[Vec<u8>]) -> Vec<u8> {
    if leaves.is_empty() {
        return vec![];
    }
    let mut hashes: Vec<Vec<u8>> = leaves
        .iter()
        .map(|l| Sha256::digest(l).to_vec())
        .collect();

    while hashes.len() > 1 {
        let mut next = Vec::with_capacity(hashes.len().div_ceil(2));
        for pair in hashes.chunks(2) {
            if pair.len() == 2 {
                let mut concat = Vec::with_capacity(64);
                concat.extend_from_slice(&pair[0]);
                concat.extend_from_slice(&pair[1]);
                next.push(Sha256::digest(&concat).to_vec());
            } else {
                next.push(pair[0].clone());
            }
        }
        hashes = next;
    }

    hashes[0].clone()
}

pub fn build_proof(leaves: &[Vec<u8>], index: usize) -> Vec<Vec<u8>> {
    if leaves.is_empty() || index >= leaves.len() {
        return Vec::new();
    }
    let mut proof = Vec::new();
    let mut hashes: Vec<Vec<u8>> = leaves.iter().map(|l| Sha256::digest(l).to_vec()).collect();
    let mut idx = index;

    while hashes.len() > 1 {
        let sibling_idx = if idx % 2 == 0 { idx + 1 } else { idx - 1 };
        if sibling_idx < hashes.len() {
            proof.push(hashes[sibling_idx].clone());
        }

        let mut next = Vec::with_capacity(hashes.len().div_ceil(2));
        for pair in hashes.chunks(2) {
            if pair.len() == 2 {
                let mut concat = Vec::with_capacity(64);
                concat.extend_from_slice(&pair[0]);
                concat.extend_from_slice(&pair[1]);
                next.push(Sha256::digest(&concat).to_vec());
            } else {
                next.push(pair[0].clone());
            }
        }
        hashes = next;
        idx /= 2;
    }

    proof
}
