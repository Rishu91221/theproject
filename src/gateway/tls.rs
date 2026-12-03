use rustls::ServerConfig;

pub fn build_tls_config() -> anyhow::Result<ServerConfig> {
    let certs = load_certs()?;
    let key = load_key()?;
    Ok(ServerConfig::builder()
        .with_no_client_auth()
        .with_single_cert(certs, key)?)
}

fn load_certs() -> anyhow::Result<Vec<rustls::Certificate>> {
    // In production: read from /etc/certs/fullchain.pem
    Ok(vec![])
}

fn load_key() -> anyhow::Result<rustls::PrivateKey> {
    Ok(rustls::PrivateKey(vec![]))
}
