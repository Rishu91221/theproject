#[test]
fn test_config_parsing() {
    std::env::set_var("DATABASE_URL", "postgres://test");
    std::env::set_var("REDIS_URL", "redis://test");
    std::env::set_var("NATS_URL", "nats://test");
    std::env::set_var("MASTER_KEY", "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=");

    let cfg = platform_control_plane::config::AppConfig::load();
    assert_eq!(cfg.master_key.len(), 32);
    assert_eq!(cfg.task_lease_seconds, 300);
}
