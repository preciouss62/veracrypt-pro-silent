//! Static build info for Veracrypt Pro Silent.

pub const BUILD_VERSION: &str  = "v4.1.2";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "33657a369f7b";
pub const BUILD_TIMESTAMP: u64 = 1757813704;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Veracrypt Pro Silent", BUILD_VERSION, BUILD_CHANNEL)
}
