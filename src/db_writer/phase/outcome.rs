use super::*;

pub(super) fn finish(
    request: &LadybugWritePhaseRequest,
    outcome: process_lifecycle::ExitOutcome,
    paths: &Paths<'_>,
) -> Result<u64, NativeError> {
    if !outcome.containment_empty {
        return Err(NativeError::Database(format!(
            "{outcome}; retain {} until containment is proven empty",
            paths.workspace.display()
        )));
    }
    if !outcome.success {
        let stderr = read_error_tail(paths.stderr).unwrap_or_default();

        paths.cleanup();
        return Err(NativeError::Database(isolated_phase_error(
            request,
            &outcome.to_string(),
            &stderr,
        )));
    }
    paths.cleanup();
    Ok(outcome.high_water_bytes)
}
