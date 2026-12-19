use super::*;

pub(super) fn current(
    options: &MaterializeOptions,
    candidates: &Option<Vec<String>>,
    cancelled: &impl Fn() -> bool,
) -> Result<Option<NativeSyntaxMaterializationResponse>, String> {
    if candidates.is_none() {
        return Ok(None);
    }
    let result = crate::api::idle_refresh(options, cancelled);
    if cancelled() {
        return Err(materialization_cancelled_error());
    }
    result
}

pub(super) fn embedded(
    options: &MaterializeOptions,
    candidates: Option<Vec<String>>,
    cancelled: &impl Fn() -> bool,
) -> Result<NativeSyntaxMaterializationResponse, String> {
    if let Some(response) = current(options, &candidates, cancelled)? {
        return Ok(response);
    }
    match candidates {
        Some(paths) => execute_candidate_materialization(options, paths),
        None => execute_materialization(options),
    }
    .map(|(_, response)| response)
}
