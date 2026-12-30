use super::*;

pub(super) fn embedded(
    options: &MaterializeOptions,
    candidates: Option<Vec<String>>,
    cancelled: &impl Fn() -> bool,
) -> Result<NativeSyntaxMaterializationResponse, String> {
    if cancelled() {
        return Err(materialization_cancelled_error());
    }
    match candidates {
        Some(paths) => execute_candidate_materialization(options, paths),
        None => execute_materialization(options),
    }
    .map(|(_, response)| response)
}
