use super::*;
pub(super) fn write_database_isolated(
    request: &LadybugWriteRequest,
    mut consumed: impl FnMut(usize),
) -> Result<LadybugWriteMetrics, NativeError> {
    isolate::write_database_isolated_with(request, |request, phase| {
        let copy = match &phase {
            LadybugWritePhase::Copy { index, .. } => Some(*index),
            _ => None,
        };
        let bytes = run_phase(request, phase)?;
        if let Some(index) = copy {
            consumed(index);
        }
        Ok(bytes)
    })
}
