use super::{build_request, execution::refresh_plan_is_current, options::*, read_manifest};
use crate::protocol::NativeSyntaxMaterializationResponse;
use crate::storage::managed::GraphStorage;
use std::path::Path;

type Probe = Result<Option<NativeSyntaxMaterializationResponse>, String>;

/// Reconcile without staging run and worker directories on an unchanged graph.
/// Any change still follows normal writer admission and isolated execution.
pub(crate) fn idle_refresh(options: &MaterializeOptions, cancelled: &impl Fn() -> bool) -> Probe {
    if crate::api::syntax_v6() {
        return Ok(None);
    }
    legacy(options, cancelled)
}
fn legacy(options: &MaterializeOptions, cancelled: &impl Fn() -> bool) -> Probe {
    let Some(root) = &options.storage_root else {
        return Ok(None);
    };
    let identity = capture_materialization_identity(options)?;
    validate_configured_storage_root(options, identity.as_ref())?;
    let store = GraphStorage::managed(root.clone());
    let Some(snapshot) = store.resolve_active_read().map_err(|e| e.to_string())? else {
        return Ok(None);
    };
    let mut response = compare(options, &snapshot.manifest_path, cancelled)?;
    if !refresh_plan_is_current(&response) {
        return Ok(None);
    }
    if let Some(identity) = identity {
        identity.validate()?;
    }
    // A busy writer or a replaced pointer invalidates this observation.
    // Retry discovery without staging a worker or a managed run.
    if !store.confirm_unchanged(&snapshot)? {
        return Err("managed_refresh_snapshot_unconfirmed".into());
    }
    response.active_generation = Some(snapshot.generation_id);
    Ok(Some(response))
}

mod compare;
use compare::compare;
