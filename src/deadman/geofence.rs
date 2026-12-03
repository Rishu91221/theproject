use std::collections::HashSet;

pub fn is_allowed_country(ip: &str, allowlist: &HashSet<String>) -> bool {
    if allowlist.is_empty() {
        return true;
    }
    let country = lookup_country(ip);
    allowlist.contains(&country)
}

fn lookup_country(_ip: &str) -> String {
    // In production: use maxminddb crate with GeoLite2 database
    "US".to_string()
}

pub fn is_allowed_region(region: &str, allowlist: &HashSet<String>) -> bool {
    allowlist.is_empty() || allowlist.contains(region)
}
