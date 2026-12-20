use crate::storage::locks::{FixedControlError, FixedControlProblem as Problem};
use crate::storage::maintenance::legacy::guard::{invalid, LegacyPhase, Observation, Record};

pub(super) fn prepare(after: &mut Record, before_version: u64) -> Result<(), FixedControlError> {
    after.phase = LegacyPhase::Preparing;
    after.operator_pending = false;
    after.pending_source_stamp = None;
    after.version = before_version
        .checked_add(1)
        .ok_or_else(|| invalid(Problem::InvalidRecord))?;
    Ok(())
}

pub(super) fn publishable(
    observation: &crate::storage::maintenance::legacy::bootstrap::PreparedSourceObservation,
) -> Option<&Observation> {
    let observed = &observation.observed;
    matches!(
        observed.record.phase,
        LegacyPhase::Active | LegacyPhase::Removed
    )
    .then_some(observed)
}
