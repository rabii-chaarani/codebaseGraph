use super::super::super::FixedControlError;
use super::super::super::{invalid, LegacyClosedVersion};
use super::super::errors::staging_trace;
use super::super::StagingJob;
use super::CleanupMemory;
use crate::storage::maintenance::legacy::guard::LegacyPhase;

pub(super) fn refresh_recovery(
    job: &mut StagingJob,
    memory: &CleanupMemory,
) -> Result<bool, FixedControlError> {
    job.scope
        .refresh_publication_recovery(memory, job.owner.as_ref())
        .map_err(|error| staging_trace("publication recovery preparation", error))
}

pub(super) fn verify(
    job: &StagingJob,
    memory: &CleanupMemory,
) -> Result<LegacyClosedVersion, FixedControlError> {
    if !job.owner.as_ref().ok_or_else(invalid)?.is_current(memory)? {
        return Err(staging_trace("retained owner changed", invalid()));
    }
    job.original.ok_or_else(invalid)
}

pub(super) fn removed(job: &StagingJob) -> Result<bool, FixedControlError> {
    Ok(job.phase()? == LegacyPhase::Removed)
}
