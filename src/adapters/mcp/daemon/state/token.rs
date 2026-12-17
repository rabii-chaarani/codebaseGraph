use super::super::{identity::hex_digest, McpDaemonSpec};
use std::time::{SystemTime, UNIX_EPOCH};
#[cfg(unix)]
use std::{fs::File, io::Read};
pub(in crate::adapters::mcp::daemon) fn rotating_control_token(spec: &McpDaemonSpec) -> String {
    #[cfg(unix)]
    {
        let mut entropy = [0_u8; 32];
        if File::open("/dev/urandom")
            .and_then(|mut source| source.read_exact(&mut entropy))
            .is_ok()
        {
            return entropy.iter().map(|byte| format!("{byte:02x}")).collect();
        }
    }
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    hex_digest(
        format!(
            "{}:{}:{}:{}",
            spec.repository_fingerprint,
            std::process::id(),
            now,
            spec.endpoint
        )
        .as_bytes(),
    )
}
