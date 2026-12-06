use super::super::super::{
    addresses::OWNER,
    mutation::recover::recover_source_state,
    observation::{observe_files, Observation},
    phase::LegacyPhase,
};
use super::super::target::Target;
use crate::storage::maintenance::collection::budget::MutationGrant;
use {
    crate::storage::locks::FixedControlError, crate::storage::locks::FixedControlProblem,
    crate::storage::locks::FixedLockedFile,
};

pub(super) fn recover(
    target: &Target,
    gate: &FixedLockedFile,
    grant: &mut MutationGrant,
) -> Result<Option<Observation>, FixedControlError> {
    recover_source_state(&target.root, gate.file(), &target.state, OWNER, grant)?;
    let observed = observe_files(&target.root, gate.file(), &target.state)?;
    if observed.binding.encode() != target.binding.encode() {
        return Err(FixedControlError::Invalid(FixedControlProblem::Changed));
    }
    match observed.record.phase {
        LegacyPhase::Active => Ok(None),
        LegacyPhase::Retiring => Err(FixedControlError::Invalid(FixedControlProblem::Busy)),
        _ => Ok(Some(observed)),
    }
}

pub(super) fn reactivate(observed: &mut Observation) -> Result<(), FixedControlError> {
    let record = &mut observed.record;
    let invalid = || FixedControlError::Invalid(FixedControlProblem::InvalidRecord);
    record.phase = LegacyPhase::Active;
    record.operator_pending = false;
    record.pending_source_stamp = None;
    record.version = record.version.checked_add(1).ok_or_else(invalid)?;
    // Renew the job so that an old preparation cannot authorize a later closure.
    getrandom::fill(&mut record.job).map_err(|_| invalid())?;
    Ok(())
}
