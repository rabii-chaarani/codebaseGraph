use super::{discovery, Search};
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance_admission::PreparedPrivateMetadata;
use crate::storage::maintenance_budget::MemoryBox;
use crate::storage::maintenance_legacy_generations_engine::{
    prepare_root_cohort_boxed, root_cohort_control_exists, Job, LegacyNativePreparationState,
};
use crate::storage::maintenance_ownership::ReferenceDomain;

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
