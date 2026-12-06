use super::{active, authority, site, Search};
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::MemoryBox;
use crate::storage::maintenance::legacy::bootstrap::AcceptedLegacyRootCohort;
use crate::storage::maintenance::legacy::generations_engine::Job;
use crate::storage::maintenance::lifecycle::admission::PreparedPrivateMetadata;

mod configuration;

#[inline(never)]
pub(super) fn select_job(
    search: &Search<'_>,
    metadata: &PreparedPrivateMetadata,
    cohort: Option<MemoryBox<AcceptedLegacyRootCohort>>,
) -> Result<Option<MemoryBox<Job>>, FixedControlError> {
    if cohort.is_none() && !search.is_direct() {
        return Ok(None);
    }
    let config = search.configuration()?;
    let Some(mut active) = active::observe(metadata, search.mode)? else {
        return Ok(None);
    };
    if config.direct.is_some() {
        return Ok(None);
    }
    let site = if search.is_direct() {
        site::direct::discover(search.target, &active, cohort.is_some())?
    } else {
        site::managed::discover(&mut active, config.storage, search.cancel)?
    };
    let Some(site) = site else {
        return Ok(None);
    };
    authority::prepare(search, active, site, cohort)
}
