use super::*;

pub(super) fn state(state_path: &Path, value: serde_json::Value) -> Result<(), String> {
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

            containment::confirm_empty(&descriptor)?;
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
