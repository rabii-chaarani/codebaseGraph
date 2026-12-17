use super::process::pid_is_alive;
use super::{config::McpDaemonSpec, identity::hex_digest};
use crate::storage::atomic::write_json_atomically;
use fs2::FileExt;
use serde::{Deserialize, Serialize};
use std::fs::{self, File, OpenOptions};
#[cfg(unix)]
use std::io::Read;
use std::path::Path;
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const DAEMON_FAILURE_SCHEMA_VERSION: u64 = 1;
pub(super) const MAX_FAILURE_MESSAGE_BYTES: usize = 4 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(super) struct McpDaemonState {
    pub(crate) pid: u32,
    pub(crate) version: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) started_at_unix_ms: Option<u64>,
    pub(crate) endpoint: String,
    pub(crate) repository_fingerprint: String,
    pub(crate) service_id: String,
    pub(crate) control_token: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub(super) struct McpDaemonFailure {
    schema_version: u64,
    pub(super) recorded_at_unix_ms: u64,
    pid: u32,
    version: String,
    repository_fingerprint: String,
    service_id: String,
    pub(super) phase: String,
    pub(super) message: String,
}

pub(super) fn acquire_bounded_lock(path: &Path, timeout: Duration) -> Result<File, String> {
    let file = open_private_file(path)?;
    let deadline = Instant::now() + timeout;
    loop {
        match file.try_lock_exclusive() {
            Ok(()) => return Ok(file),
            Err(error)
                if error.kind() == std::io::ErrorKind::WouldBlock && Instant::now() < deadline =>
            {
                thread::sleep(Duration::from_millis(25));
            }
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                return Err(format!(
                    "timed out waiting for daemon service lock {}",
                    path.display()
                ));
            }
            Err(error) => {
                return Err(format!(
                    "failed to acquire daemon service lock {}: {error}",
                    path.display()
                ));
            }
        }
    }
}

pub(super) fn read_daemon_state(path: &Path) -> Result<McpDaemonState, String> {
    let text = fs::read_to_string(path)
        .map_err(|error| format!("failed to read daemon state {}: {error}", path.display()))?;
    serde_json::from_str(&text)
        .map_err(|error| format!("failed to decode daemon state {}: {error}", path.display()))
}

pub(super) fn read_daemon_failure(path: &Path) -> Result<McpDaemonFailure, String> {
    let text = fs::read_to_string(path)
        .map_err(|error| format!("failed to read daemon failure {}: {error}", path.display()))?;
    serde_json::from_str(&text).map_err(|error| {
        format!(
            "failed to decode daemon failure {}: {error}",
            path.display()
        )
    })
}

pub(super) fn write_daemon_failure(
    spec: &McpDaemonSpec,
    phase: &str,
    message: &str,
) -> Result<McpDaemonFailure, String> {
    let failure = McpDaemonFailure {
        schema_version: DAEMON_FAILURE_SCHEMA_VERSION,
        recorded_at_unix_ms: now_unix_ms(),
        pid: std::process::id(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        repository_fingerprint: spec.repository_fingerprint.clone(),
        service_id: spec.service_id.clone(),
        phase: phase.to_string(),
        message: truncate_utf8(message, MAX_FAILURE_MESSAGE_BYTES),
    };
    let value = serde_json::to_value(&failure).map_err(|error| error.to_string())?;
    write_json_atomically(&spec.failure_path(), &value).map_err(|error| {
        format!(
            "failed to write daemon failure {}: {error}",
            spec.failure_path().display()
        )
    })?;
    set_private_permissions(&spec.failure_path())?;
    Ok(failure)
}

pub(super) fn record_daemon_failure_message(
    spec: &McpDaemonSpec,
    phase: &str,
    message: impl Into<String>,
) -> String {
    let message = message.into();
    match write_daemon_failure(spec, phase, &message) {
        Ok(_) => message,
        Err(error) => format!("{message}; additionally failed to record daemon failure: {error}"),
    }
}

pub(super) fn record_service_failure_if_newer(
    spec: &McpDaemonSpec,
    attempt_started_at: u64,
    phase: &str,
    message: &str,
) {
    if read_daemon_failure(&spec.failure_path())
        .ok()
        .is_some_and(|failure| failure.recorded_at_unix_ms >= attempt_started_at)
    {
        return;
    }
    let _ = write_daemon_failure(spec, phase, message);
}

pub(super) fn append_latest_failure(
    spec: &McpDaemonSpec,
    message: String,
    attempt_started_at: u64,
) -> String {
    match read_daemon_failure(&spec.failure_path()) {
        Ok(failure) if failure.recorded_at_unix_ms >= attempt_started_at => format!(
            "{message}: latest daemon failure during {}: {}",
            failure.phase, failure.message
        ),
        _ => message,
    }
}

pub(super) fn validate_daemon_identity(
    spec: &McpDaemonSpec,
    state: &McpDaemonState,
) -> Result<(), String> {
    if state.repository_fingerprint != spec.repository_fingerprint {
        return Err(
            "managed MCP daemon repository fingerprint does not match setup config".to_string(),
        );
    }
    if state.service_id != spec.service_id {
        return Err("managed MCP daemon service identity does not match setup config".to_string());
    }
    Ok(())
}

pub(super) fn remove_stale_daemon_state(spec: &McpDaemonSpec) {
    let Ok(state) = read_daemon_state(&spec.state_path()) else {
        return;
    };
    if state.repository_fingerprint == spec.repository_fingerprint
        && state.service_id == spec.service_id
        && !pid_is_alive(state.pid)
    {
        remove_state_if_owned(&spec.state_path(), state.pid);
    }
}

pub(super) fn now_unix_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
        .try_into()
        .unwrap_or(u64::MAX)
}

pub(super) fn truncate_utf8(value: &str, max_bytes: usize) -> String {
    if value.len() <= max_bytes {
        return value.to_string();
    }
    let mut boundary = max_bytes.min(value.len());
    while boundary > 0 && !value.is_char_boundary(boundary) {
        boundary -= 1;
    }
    value[..boundary].to_string()
}

pub(super) fn write_private_state(path: &Path, state: &McpDaemonState) -> Result<(), String> {
    let value = serde_json::to_value(state).map_err(|error| error.to_string())?;
    write_json_atomically(path, &value)
        .map_err(|error| format!("failed to write daemon state {}: {error}", path.display()))?;
    set_private_permissions(path)?;
    Ok(())
}

pub(super) fn open_private_file(path: &Path) -> Result<File, String> {
    let file = OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(path)
        .map_err(|error| format!("failed to open daemon lock {}: {error}", path.display()))?;
    set_private_permissions(path)?;
    Ok(file)
}

#[cfg(unix)]
fn set_private_permissions(path: &Path) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(0o600))
        .map_err(|error| format!("failed to protect daemon state {}: {error}", path.display()))
}

#[cfg(not(unix))]
fn set_private_permissions(_path: &Path) -> Result<(), String> {
    Ok(())
}

pub(super) fn remove_state_if_owned(path: &Path, pid: u32) {
    if read_daemon_state(path)
        .ok()
        .is_some_and(|state| state.pid == pid)
    {
        let _ = fs::remove_file(path);
    }
}

pub(super) fn rotating_control_token(spec: &McpDaemonSpec) -> String {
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
