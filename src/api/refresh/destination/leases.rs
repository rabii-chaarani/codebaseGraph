use super::resolve_refresh_runtime;
use super::{initialize_refresh_destination, refresh_lock_path};
use crate::api::context::RepoRuntime;
use crate::api::contracts::RepoSelector;
use crate::storage::locks::try_open_locked;
use crate::storage::locks::LockMode;
use crate::storage::locks::RefreshLease;

pub(in crate::api::refresh) fn acquire_refresh_lease(
    runtime: &RepoRuntime,
) -> Result<Option<RefreshLease>, String> {
    let lock_path = refresh_lock_path(runtime);
    initialize_refresh_destination(runtime)
        .map_err(crate::error::NativeError::InvalidInput)
        .and_then(|()| try_open_locked(&lock_path, LockMode::Exclusive))
        .map_err(|error| {
            format!(
                "failed to acquire refresh ownership {}: {error}",
                lock_path.display()
            )
        })
}

fn acquire_watch_lease(runtime: &RepoRuntime) -> Result<RefreshLease, String> {
    initialize_refresh_destination(runtime)?;
    try_open_locked(refresh_lock_path(runtime), LockMode::Exclusive)
        .map_err(|error| format!("failed to acquire refresh ownership: {error}"))?
        .ok_or_else(|| "another process already owns repository refresh monitoring".to_string())
}

pub(in crate::api::refresh) fn watch_destination(
    selector: &RepoSelector,
    once: bool,
) -> Result<(RepoRuntime, Option<RefreshLease>), String> {
    let runtime = resolve_refresh_runtime(selector)?;
    runtime.require_graph_write()?;
    let lease = (!once).then(|| acquire_watch_lease(&runtime)).transpose()?;
    Ok((runtime, lease))
}
