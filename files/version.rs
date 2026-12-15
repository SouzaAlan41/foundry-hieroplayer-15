//! Static build info for Foundry Hieroplayer 15.

pub const BUILD_VERSION: &str  = "v1.6.28";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "28607637ef57";
pub const BUILD_TIMESTAMP: u64 = 1726181636;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Foundry Hieroplayer 15", BUILD_VERSION, BUILD_CHANNEL)
}
