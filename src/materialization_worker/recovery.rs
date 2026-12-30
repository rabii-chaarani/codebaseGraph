use super::*;
pub(super) fn recover_orphan_worker(
    options: &MaterializeOptions,
    should_cancel: &impl Fn() -> bool,
) -> Result<(), String> {
    let state_path = worker_state_path(options)?;
    if state_path.exists() {
        let state = state::load(&state_path)?;
        retire::state(&state_path, state, options)?;
    }
    if should_cancel() {
        return Err(materialization_cancelled_error());
    }
    Ok(())
}
