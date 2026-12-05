use super::{COORDINATOR_PROTOCOL_VERSION, MAX_FRAME_BYTES};
use crate::api::context::resolve_runtime;
use crate::api::RepoSelector;
use crate::storage::layout::{direct::DirectLayout, managed::ManagedLayout};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static TOKEN_SEQUENCE: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Debug)]
pub(super) struct CoordinatorControlPaths {
    pub(super) lock: PathBuf,
    pub(super) state: PathBuf,
    pub(super) managed_initialization: Option<ManagedLayout>,
    pub(super) direct_initialization: Option<DirectLayout>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct CoordinatorState {
    pub(super) version: u64,
    pub(super) endpoint: SocketAddr,
    pub(super) token: String,
    pub(super) pid: u32,
    #[serde(default)]
    pub(super) supports_deadlines: bool,
}

pub(super) fn coordinator_control_paths(
    selector: &RepoSelector,
) -> Result<CoordinatorControlPaths, String> {
    let runtime = resolve_runtime(selector)?;
    if let Some(storage_root) = runtime.storage_root.as_ref() {
        let layout = ManagedLayout::new(storage_root);
        return Ok(CoordinatorControlPaths {
            lock: layout.coordinator_lock_path(),
            state: layout.coordinator_state_path(),
            managed_initialization: Some(layout),
            direct_initialization: None,
        });
    }
    let layout = DirectLayout::new(&runtime.db_path, &runtime.manifest_path);
    Ok(CoordinatorControlPaths {
        lock: layout.coordinator_lock_path(),
        state: layout.coordinator_state_path(),
        managed_initialization: None,
        direct_initialization: Some(layout),
    })
}

pub(super) fn read_coordinator_state(path: &Path) -> Result<CoordinatorState, String> {
    let metadata = fs::symlink_metadata(path)
        .map_err(|error| format!("failed to inspect repository coordinator state: {error}"))?;
    if metadata.file_type().is_symlink() || !metadata.is_file() {
        return Err(format!(
            "repository coordinator state must be a real file: {}",
            path.display()
        ));
    }
    let bytes = fs::read(path)
        .map_err(|error| format!("failed to read repository coordinator state: {error}"))?;
    if bytes.len() > MAX_FRAME_BYTES {
        return Err("repository coordinator state is too large".to_string());
    }
    let state: CoordinatorState = serde_json::from_slice(&bytes)
        .map_err(|error| format!("failed to parse repository coordinator state: {error}"))?;
    validate_state(&state)?;
    Ok(state)
}

pub(super) fn validate_state(state: &CoordinatorState) -> Result<(), String> {
    if state.version != COORDINATOR_PROTOCOL_VERSION {
        return Err(format!(
            "unsupported repository coordinator protocol version {}",
            state.version
        ));
    }
    if !state.endpoint.ip().is_loopback() || state.token.len() != 64 {
        return Err("repository coordinator state is invalid".to_string());
    }
    Ok(())
}

pub(super) fn coordinator_token(endpoint: SocketAddr) -> String {
    let sequence = TOKEN_SEQUENCE.fetch_add(1, Ordering::Relaxed);
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let mut digest = Sha256::new();
    digest.update(std::process::id().to_le_bytes());
    digest.update(timestamp.to_le_bytes());
    digest.update(sequence.to_le_bytes());
    digest.update(endpoint.to_string().as_bytes());
    digest
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

pub(super) fn remove_owned_state(path: &Path, token: &str) {
    if read_coordinator_state(path)
        .ok()
        .is_some_and(|state| state.token == token)
    {
        let _ = fs::remove_file(path);
    }
}

#[cfg(unix)]
pub(super) fn restrict_state_permissions(path: &Path) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(0o600))
        .map_err(|error| format!("failed to restrict repository coordinator state: {error}"))
}

#[cfg(not(unix))]
pub(super) fn restrict_state_permissions(_path: &Path) -> Result<(), String> {
    Ok(())
}
