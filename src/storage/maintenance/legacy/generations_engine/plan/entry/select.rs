use super::super::Preparation;
use super::{LegacyNativePreparationState, Request, WorkResult};
use crate::storage::maintenance::legacy::generations_engine::selection;

mod metadata;

pub(super) fn prepare(
    request: Request<'_>,
    state: &mut LegacyNativePreparationState,
) -> WorkResult {
    let metadata = metadata::prepare(&request)?;
    let search = selection::Search {
        target: request.target,
        binding: request.binding,
        mode: request.mode,
        memory: request.memory,
        cancel: request.cancel,
    };
    let Some(job) = selection::select_or_resume(&search, request.domain, state, &metadata)? else {
        return Ok(None);
    };
    let preparation = Preparation::new(
        request.target,
        request.domain,
        request.expected,
        request.memory,
        request.cancel,
    );
    super::super::job(&preparation, state, job, metadata)
}
