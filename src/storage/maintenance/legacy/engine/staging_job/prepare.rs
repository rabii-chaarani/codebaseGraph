mod job;

use super::super::{
    dispatch::Request, source, stream::LegacyStreamKind, FixedControlError, LegacyPreparationState,
    MemoryBox, Preparation,
};
use super::continuation::Continuation;
use super::metadata::slot::observe_slot;

#[inline(never)]
pub(in crate::storage::maintenance::legacy::engine) fn prepare(
    request: &Request<'_>,
    state: &mut LegacyPreparationState,
    cohort: MemoryBox<source::AcceptedLegacyRootCohort>,
) -> Preparation {
    let _temporary = request
        .memory
        .reserve(65536)
        .map_err(FixedControlError::Resource)?;
    let slot = observe_slot(request)?;
    if slot
        .header
        .as_ref()
        .is_some_and(|header| header.kind() != LegacyStreamKind::Staging)
    {
        return Ok(None);
    }
    let Some(job) = job::take(request, state, &cohort, slot.header.as_deref())? else {
        return Ok(None);
    };
    Continuation::from_request(request).continue_job(job, cohort, slot)
}
