mod bind;
mod probe;

use super::super::super::{
    dispatch::Request, source, stream, CleanupMemory, FixedControlError, LegacyPreparationState,
    MemoryBox,
};
use super::super::state::StagingJob;

#[inline(never)]
pub(super) fn prepare_staging_job(
    request: &Request<'_>,
    cohort: &source::AcceptedLegacyRootCohort,
    header: Option<&stream::LegacyStreamHeader>,
) -> Result<Option<MemoryBox<StagingJob>>, FixedControlError> {
    let path = request.target.state_root.join("native-staging");
    let Some(root) = probe::open(&path)? else {
        return Ok(None);
    };
    let observed = probe::source(request, &path, cohort)?;
    if observed.owner.is_none() && !probe::known_payload(&root)? {
        return Ok(None);
    }
    observed.bind(root, header, request.memory).map(Some)
}

pub(super) fn take(
    request: &Request<'_>,
    state: &mut LegacyPreparationState,
    cohort: &source::AcceptedLegacyRootCohort,
    header: Option<&stream::LegacyStreamHeader>,
) -> Result<Option<MemoryBox<StagingJob>>, FixedControlError> {
    if state.staging.is_none() {
        state.staging = prepare_staging_job(request, cohort, header)?;
    }
    Ok(state.staging.take())
}
