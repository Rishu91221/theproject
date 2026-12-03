use rustls::pki_types::{CertificateDer, PrivateKeyDer};
use rustls::ServerConfig;

pub fn build_tls_config() -> anyhow::Result<ServerConfig> {
    let certs = load_certs()?;
    let key = load_key()?;
    Ok(ServerConfig::builder()
        .with_no_client_auth()
        .with_single_cert(certs, key)?)
}

fn load_certs() -> anyhow::Result<Vec<CertificateDer<'static>>> {
    Ok(Vec::new())
}

fn load_key() -> anyhow::Result<PrivateKeyDer<'static>> {
    Err(anyhow::anyhow!("TLS key not configured"))
}
