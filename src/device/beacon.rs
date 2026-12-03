use rand::Rng;

/// Compute a Poisson-jittered beacon interval in seconds.
/// `base` is the nominal interval (e.g., 60s).
/// `jitter_pct` is the fraction of base to jitter (e.g., 0.4 = ±40%).
pub fn poisson_jitter(base: u64, jitter_pct: f64) -> u64 {
    let mut rng = rand::thread_rng();
    let jitter_max = (base as f64 * jitter_pct).max(1.0) as u64;
    let delta = rng.gen_range(0..=jitter_max);
    let sign = rng.gen_bool(0.5);
    let result = if sign { base.saturating_add(delta) } else { base.saturating_sub(delta) };
    result.clamp(20, 1200)
}

/// Compute the next wake time given a device's base interval.
pub fn next_interval(base: u64) -> u64 {
    poisson_jitter(base, 0.4)
}
