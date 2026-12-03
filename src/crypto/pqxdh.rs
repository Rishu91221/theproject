use hkdf::Hkdf;
use sha2::Sha256;

pub const KDF_INFO: &[u8] = b"pqxdh-root-v1";

pub fn derive_shared(x25519_shared: &[u8], kyber_shared: &[u8]) -> Vec<u8> {
    let mut combined = Vec::with_capacity(x25519_shared.len() + kyber_shared.len());
    combined.extend_from_slice(x25519_shared);
    combined.extend_from_slice(kyber_shared);

    let hk = Hkdf::<Sha256>::new(None, &combined);
    let mut out = [0u8; 32];
    hk.expand(KDF_INFO, &mut out)
        .expect("HKDF expand must succeed");
    out.to_vec()
}

pub fn derive_session_key(root: &[u8], salt: &[u8]) -> Vec<u8> {
    let hk = Hkdf::<Sha256>::new(Some(salt), root);
    let mut out = [0u8; 32];
    hk.expand(b"session-key", &mut out).expect("hkdf");
    out.to_vec()
}

pub fn generate_x25519_pair() -> (Vec<u8>, Vec<u8>) {
    use rand::rngs::OsRng;
    use x25519_dalek::{PublicKey, StaticSecret};

    let secret = StaticSecret::random_from_rng(OsRng);
    let public = PublicKey::from(&secret);
    (secret.to_bytes().to_vec(), public.to_bytes().to_vec())
}

pub fn x25519_dh(private: &[u8], public: &[u8]) -> Option<Vec<u8>> {
    if private.len() != 32 || public.len() != 32 {
        return None;
    }
    let mut priv_arr = [0u8; 32];
    priv_arr.copy_from_slice(private);
    let mut pub_arr = [0u8; 32];
    pub_arr.copy_from_slice(public);

    let secret = x25519_dalek::StaticSecret::from(priv_arr);
    let public = x25519_dalek::PublicKey::from(pub_arr);
    let shared = secret.diffie_hellman(&public);
    Some(shared.as_bytes().to_vec())
}
