use super::{
    observation::ObservedScope, AcceptedLegacyRootCohort, FixedControlError, Job, MemoryBox, Search,
};
use crate::storage::maintenance::legacy::bootstrap::LegacySourceOwner;
use crate::storage::maintenance::legacy::generations_engine::boxed;
use crate::storage::maintenance::lifecycle::ownership::PreparedAutomaticDirect;

pub(super) fn job(
    search: &Search<'_>,
    observed: ObservedScope,
    cohort: Option<MemoryBox<AcceptedLegacyRootCohort>>,
    owner: Option<LegacySourceOwner>,
    automatic: Option<MemoryBox<PreparedAutomaticDirect>>,
) -> Result<Option<MemoryBox<Job>>, FixedControlError> {
    boxed(
        Job {
            mode: search.mode,
            scope: observed.scope,
            owner,
            cohort,
            automatic,
            member: observed.site.member,
            storage: observed.site.storage,
            member_name: observed.active.name,
            member_len: observed.active.len as u8,
            proof: None,
            current: None,
        },
        search.memory,
    )
    .map(Some)
}
