use sha2::{Digest, Sha256};

pub fn sha256(data: &[u8]) -> String {
    hex::encode(Sha256::digest(data))
}

pub fn verify(expected: &str, data: &[u8]) -> bool {
    let actual = sha256(data);
    constant_time_str_eq(&actual, expected)
}

pub fn constant_time_str_eq(a: &str, b: &str) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut result = 0u8;
    for (x, y) in a.bytes().zip(b.bytes()) {
        result |= x ^ y;
    }
    result == 0
}

pub struct Manifest {
    pub root: String,
    pub size: u64,
    pub chunk_count: u64,
}

pub fn build_manifest(data: &[u8], chunk_size: u64) -> Manifest {
    let chunk_count = if chunk_size == 0 { 0 } else { (data.len() as u64).div_ceil(chunk_size) };
    Manifest {
        root: sha256(data),
        size: data.len() as u64,
        chunk_count,
    }
}
