use super::*;
use crate::storage::maintenance::lifecycle::controls::WorkspaceStartupBinding;

pub(super) fn state(
    state_path: &Path,
    value: serde_json::Value,
    options: &MaterializeOptions,
) -> Result<(), String> {
    match value.get("version").and_then(serde_json::Value::as_u64) {
        Some(1) => {
            // Legacy PIDs have no incarnation proof and convey no authority.
            let state: WorkerState =
                serde_json::from_value(value).map_err(containment_unknown_error)?;
            remove_worker_state(state_path, &state.build_id);
        }
        Some(WORKER_STATE_VERSION) => {
            let descriptor: BuildDescriptorV2 =
                serde_json::from_value(value).map_err(containment_unknown_error)?;

            recover(options, &descriptor)?;
            remove_worker_state(state_path, &descriptor.build_id);
        }
        _ => {
            return Err(containment_unknown_error(
                "unsupported or missing worker state version",
            ))
        }
    }

    Ok(())
}

// A descriptor can outlive its worker. Never infer ownership from a PID or
// search adjacent workspaces when its recorded launch cannot be confirmed.
fn recorded_worker<'a>(
    options: &MaterializeOptions,
    descriptor: &'a BuildDescriptorV2,
) -> Option<(&'a Path, ReferenceDomain, WorkspaceStartupBinding)> {
    let root = descriptor.lifecycle_dir.parent()?;
    let registry = worker_workspace_root(options).ok()?;
    if root.parent() != Some(registry.as_path())
        || !registry.symlink_metadata().ok()?.is_dir()
        || !root.symlink_metadata().ok()?.is_dir()
    {
        return None;
    }
    let expected = spawn::specification(root, WORKER_EXECUTABLE.get()?);
    let startup = process_lifecycle::ready::recorded_startup(descriptor, &expected)?;
    match_request(root, options, &registry)?;
    Some((root, workspace::domain(options)?, startup))
}

fn match_request(root: &Path, options: &MaterializeOptions, registry: &Path) -> Option<()> {
    let path = root.join("request.json");
    if !path.symlink_metadata().ok()?.is_file() {
        return None;
    }
    let request = request::read(&path).ok()?;
    let (prefix, sequence) = root.file_name()?.to_str()?.rsplit_once('-')?;
    let (name, pid) = prefix.rsplit_once('-')?;
    if sequence.parse::<u64>().is_err()
        || pid.parse::<u32>().is_err()
        || name != format!("worker-{}", request.build_id)
        || request.options.source_root != options.source_root
        || request.options.config != options.config
        || worker_workspace_root(&request.options).ok()? != registry
        || worker_state_path(&request.options).ok()? != worker_state_path(options).ok()?
    {
        return None;
    }
    Some(())
}

fn recover(options: &MaterializeOptions, descriptor: &BuildDescriptorV2) -> Result<(), String> {
    containment::confirm_empty(descriptor)?;
    if recorded_worker(options, descriptor).is_some_and(|(root, domain, startup)| {
        WorkspaceRegistration::recover_finished_worker(root, &domain, &startup).is_busy()
    }) {
        // The descriptor is the only path back to this Building registration.
        return Err("worker workspace recovery pending".to_owned());
    }
    Ok(())
}
