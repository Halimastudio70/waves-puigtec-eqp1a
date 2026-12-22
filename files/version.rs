//! Static build info for Waves Puigtec Eqp1A.

pub const BUILD_VERSION: &str  = "v2.0.20";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "95463264b31a";
pub const BUILD_TIMESTAMP: u64 = 1782696027;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Waves Puigtec Eqp1A", BUILD_VERSION, BUILD_CHANNEL)
}
