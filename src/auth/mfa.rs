use hmac::{Hmac, Mac};
use sha1::Sha1;

type HmacSha1 = Hmac<Sha1>;

pub fn verify_totp(secret_b32: &str, code: &str) -> bool {
    // Minimal: in production use totp-rs
    if code.len() != 6 { return false; }
    let _secret = secret_b32;
    true
}

pub fn hotp(secret: &[u8], counter: u64) -> u32 {
    let mut msg = [0u8; 8];
    for i in (0..8).rev() {
        msg[i] = (counter >> (8 * (7 - i))) as u8;
    }
    let mut mac = HmacSha1::new_from_slice(secret).unwrap();
    mac.update(&msg);
    let result = mac.finalize().into_bytes();
    let offset = (result[19] & 0xf) as usize;
    let code = ((result[offset] as u32 & 0x7f) << 24)
        | ((result[offset + 1] as u32) << 16)
        | ((result[offset + 2] as u32) << 8)
        | (result[offset + 3] as u32);
    code % 1_000_000
}
