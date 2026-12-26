use super::super::super::super::{staging::StagingAssociation, CleanupMemory, LegacyClosedVersion};
use super::super::types::LegacyStagingCohortDone;
use super::{FixedControlError, LegacyPhase, StagingAction, StagingJob};
use crate::storage::locks::{FixedControlKind, FixedFileStamp};

pub(super) fn retire(
    job: &mut StagingJob,
    seal: StagingAssociation,
    memory: &CleanupMemory,
) -> Result<StagingAction, FixedControlError> {
    job.prepare_phase(LegacyPhase::Retiring, memory)?;
    Ok(StagingAction::Retire(seal))
}

pub(in crate::storage::maintenance::legacy::engine::staging_job::retire::contents) fn complete(
    job: &mut StagingJob,
    original: LegacyClosedVersion,
    memory: &CleanupMemory,
) -> Result<StagingAction, FixedControlError> {
    let directory = FixedFileStamp::capture(&job.root.pin_handle()?, FixedControlKind::Directory)?;
    job.prepare_phase(LegacyPhase::Removed, memory)?;
    Ok(StagingAction::Reopen(LegacyStagingCohortDone {
        original,
        directory,
    }))
}
