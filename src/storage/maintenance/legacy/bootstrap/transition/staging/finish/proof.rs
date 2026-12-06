use super::{LegacySourceOwner, LegacyStagingCohortDone};
use crate::storage::locks::{FixedControlError, FixedControlProblem as Problem};
use {
    crate::storage::maintenance::legacy::guard::invalid,
    crate::storage::maintenance::legacy::guard::LegacyPhase,
};

pub(super) fn verify(
    owner: &LegacySourceOwner,
    done: &LegacyStagingCohortDone,
) -> Result<(), FixedControlError> {
    if owner.record.phase != LegacyPhase::Retiring
        || !owner
            .closed_version()
            .same_job_source(done.original_source())
        || done.directory_stamp().identity() != owner.record.member
    {
        return Err(invalid(Problem::Changed));
    }
    Ok(())
}
