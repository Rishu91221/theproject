use sha2::{Digest, Sha256};

pub fn anchor_root(root: &[u8]) -> String {
    if root.is_empty() {
        return String::new();
    }
    let mut hasher = Sha256::new();
    hasher.update(b"anchor:");
    hasher.update(root);
    hex::encode(hasher.finalize())
}

pub fn verify_anchor(root: &[u8], txid: &str) -> bool {
    let expected = anchor_root(root);
    expected == txid
}
