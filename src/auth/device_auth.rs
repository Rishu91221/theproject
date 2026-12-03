use hmac::{Hmac, Mac};
use sha2::{Digest, Sha256};

type HmacSha256 = Hmac<Sha256>;

pub fn sign_request(
    psk: &[u8],
    method: &str,
    path: &str,
    timestamp: &str,
    counter: &str,
    body: &[u8],
) -> String {
    let body_hash = hex::encode(Sha256::digest(body));
    let canonical = format!("{}\n{}\n{}\n{}\n{}", method, path, timestamp, counter, body_hash);
    let mut mac = HmacSha256::new_from_slice(psk).expect("HMAC accepts any key size");
    mac.update(canonical.as_bytes());
    hex::encode(mac.finalize().into_bytes())
}

pub fn verify_request(
    psk: &[u8],
    method: &str,
    path: &str,
    timestamp: &str,
    counter: &str,
    body: &[u8],
    signature: &str,
) -> bool {
    let expected = sign_request(psk, method, path, timestamp, counter, body);
    constant_time_eq(expected.as_bytes(), signature.as_bytes())
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() { return false; }
    let mut result = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        result |= x ^ y;
    }
    result == 0
}
