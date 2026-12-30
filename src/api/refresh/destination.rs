mod leases;

pub(super) use leases::{acquire_refresh_lease, watch_destination};

use crate::api::context::resolve_runtime;
use crate::api::context::RepoRuntime;
use crate::api::contracts::RepoSelector;
use crate::storage::layout::direct::DirectLayout;
use crate::storage::layout::managed::ManagedLayout;
use std::path::PathBuf;

pub(super) fn resolve_refresh_runtime(selector: &RepoSelector) -> Result<RepoRuntime, String> {
    if crate::api::syntax_v6() {
        crate::api::syntax::check_selector(selector).map_err(|e| e.message)?;
    }
    let mut runtime = resolve_runtime(selector)?;
    runtime.release_read_leases();
    Ok(runtime)
}

pub(super) fn initialize_refresh_destination(runtime: &RepoRuntime) -> Result<(), String> {
    if let Some(root) = &runtime.storage_root {
        crate::storage::maintenance::lifecycle::ownership::initialize_fresh_managed_domain(
            &ManagedLayout::new(root),
        )
        .map_err(|error| format!("failed to initialize fresh refresh destination: {error}"))?;
    } else {
        crate::storage::maintenance::lifecycle::ownership::initialize_fresh_direct_domain(
            &DirectLayout::new(&runtime.db_path, &runtime.manifest_path),
        )
        .map_err(|error| format!("failed to initialize fresh refresh destination: {error}"))?;
    }
    Ok(())
}

pub(super) fn refresh_lock_path(runtime: &RepoRuntime) -> PathBuf {
    match runtime.storage_root.as_ref() {
        Some(storage_root) => ManagedLayout::new(storage_root).refresh_lock_path(),
        None => DirectLayout::new(&runtime.db_path, &runtime.manifest_path).refresh_lock_path(),
    }
}
