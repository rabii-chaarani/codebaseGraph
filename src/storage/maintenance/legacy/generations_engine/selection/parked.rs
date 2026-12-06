use super::{discovery, Search};
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::MemoryBox;
use crate::storage::maintenance::lifecycle::admission::PreparedPrivateMetadata;
use crate::storage::maintenance::lifecycle::ownership::ReferenceDomain;
use {
    crate::storage::maintenance::legacy::generations_engine::prepare_root_cohort_boxed,
    crate::storage::maintenance::legacy::generations_engine::root_cohort_control_exists,
    crate::storage::maintenance::legacy::generations_engine::Job,
    crate::storage::maintenance::legacy::generations_engine::LegacyNativePreparationState,
};

pub(in super::super) fn select_or_resume(
    search: &Search<'_>,
    domain: &ReferenceDomain,
    state: &mut LegacyNativePreparationState,
    metadata: &PreparedPrivateMetadata,
) -> Result<Option<MemoryBox<Job>>, FixedControlError> {
    if let Some(job) = state.job.take() {
        if job.mode != search.mode {
            state.job = Some(job);
            return Ok(None);
        }
        return Ok(Some(job));
    }
    let cohort = if root_cohort_control_exists(domain)? {
        prepare_root_cohort_boxed(search.target, search.binding, search.memory)?
    } else {
        None
    };
    discovery::select_job(search, metadata, cohort)
}
