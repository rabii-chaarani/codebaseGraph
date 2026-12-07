use super::{active::ActiveSource, site::Site, Search};
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::MemoryBox;
use crate::storage::maintenance::legacy::bootstrap::AcceptedLegacyRootCohort;
use crate::storage::maintenance::legacy::generations_engine::Job;

mod assemble;
mod automatic;
pub(in super::super) mod observation;

pub(super) fn prepare(
    search: &Search<'_>,
    active: ActiveSource,
    site: Site,
    cohort: Option<MemoryBox<AcceptedLegacyRootCohort>>,
) -> Result<Option<MemoryBox<Job>>, FixedControlError> {
    let Some(mut observed) = observation::prepare(search, active, site)? else {
        return Ok(None);
    };
    let owner = observed.reopen_owner(search.memory)?;
    let automatic = if search.is_direct() && cohort.is_none() && owner.is_none() {
        let Some(ticket) = automatic::prepare(search, &observed.site.artifact)? else {
            return Ok(None);
        };
        Some(ticket)
    } else {
        None
    };
    if owner.is_none() {
        observed.prepare_enrollment(cohort.as_deref(), automatic.is_some(), search.memory)?;
    }
    assemble::job(search, observed, cohort, owner, automatic)
}
