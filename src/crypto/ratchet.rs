use hmac::{Hmac, Mac};
use sha2::Sha256;

type HmacSha256 = Hmac<Sha256>;

#[derive(Debug, Clone)]
pub struct ChainKey {
    pub key: Vec<u8>,
}

impl ChainKey {
    pub fn new(key: Vec<u8>) -> Self {
        Self { key }
    }

    pub fn next(&self) -> (Vec<u8>, Vec<u8>) {
        let mut mac = HmacSha256::new_from_slice(&self.key).expect("HMAC accepts any key size");
        mac.update(&[0x01]);
        let message_key = mac.finalize().into_bytes().to_vec();

        let mut mac = HmacSha256::new_from_slice(&self.key).expect("HMAC accepts any key size");
        mac.update(&[0x02]);
        let next_chain = mac.finalize().into_bytes().to_vec();

        (next_chain, message_key)
    }
}

#[derive(Debug, Clone)]
pub struct DoubleRatchet {
    pub root_key: Vec<u8>,
    pub send_chain: ChainKey,
    pub recv_chain: ChainKey,
    pub send_seq: u32,
    pub recv_seq: u32,
}

impl DoubleRatchet {
    pub fn new(root_key: Vec<u8>, send_chain: Vec<u8>, recv_chain: Vec<u8>) -> Self {
        Self {
            root_key,
            send_chain: ChainKey::new(send_chain),
            recv_chain: ChainKey::new(recv_chain),
            send_seq: 0,
            recv_seq: 0,
        }
    }

    pub fn next_send_key(&mut self) -> Vec<u8> {
        let (next, msg_key) = self.send_chain.next();
        self.send_chain = ChainKey::new(next);
        self.send_seq += 1;
        msg_key
    }

    pub fn next_recv_key(&mut self) -> Vec<u8> {
        let (next, msg_key) = self.recv_chain.next();
        self.recv_chain = ChainKey::new(next);
        self.recv_seq += 1;
        msg_key
    }
}
