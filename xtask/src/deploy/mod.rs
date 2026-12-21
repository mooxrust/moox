// The release format and readiness protocol are independent of the OS.
// Deployment is deliberately limited to the supported user-service managers.
#[cfg(any(target_os = "linux", target_os = "macos"))]
mod common;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;

#[cfg(any(target_os = "linux", target_os = "macos"))]
pub use common::{execute, promote};

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
pub fn execute(_target: &str) -> anyhow::Result<()> {
    anyhow::bail!("Self-deployment is currently supported on macOS and Linux only")
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
pub fn promote(_app: &str, _fingerprint: &str) -> anyhow::Result<()> {
    anyhow::bail!("Self-deployment is currently supported on macOS and Linux only")
}
