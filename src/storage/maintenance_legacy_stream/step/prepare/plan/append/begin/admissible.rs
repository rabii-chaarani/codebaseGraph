use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance_legacy_stream::{
    protocol::frame::kind::codec::AppendRole, protocol::header::phase::Phase,
};

pub(super) fn check(
    phase: Phase,
    staging: bool,
    role: AppendRole,
) -> Result<(), FixedControlError> {
    let type_matches = (role == AppendRole::Staging) == staging;
    let phase_matches = staging
        || role == AppendRole::Cohort
        || match phase {
            Phase::Running => role == AppendRole::Cache,
            Phase::AwaitCheckpoint => role == AppendRole::Checkpoint,
            _ => true,
        };
    if type_matches && phase_matches {
        Ok(())
    } else {
        Err(FixedControlError::Invalid(
            FixedControlProblem::InvalidRecord,
        ))
    }
}
