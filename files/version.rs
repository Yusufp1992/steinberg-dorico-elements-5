//! Static build info for Steinberg Dorico Elements 5.

pub const BUILD_VERSION: &str  = "v3.5.21";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "3a05c9aaf3df";
pub const BUILD_TIMESTAMP: u64 = 1755816091;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Steinberg Dorico Elements 5", BUILD_VERSION, BUILD_CHANNEL)
}
