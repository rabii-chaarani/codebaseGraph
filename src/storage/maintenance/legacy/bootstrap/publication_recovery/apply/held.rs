use super::state::State;
use crate::storage::locks::{
    FixedControlError, FixedControlKind as Kind, FixedControlProblem as Problem, FixedFileStamp,
};
use crate::storage::maintenance::collection::budget::MutationGrant;
use crate::storage::maintenance::legacy::bootstrap::LegacySourceOwner;
use {
    crate::storage::maintenance::legacy::guard::invalid,
    crate::storage::maintenance::legacy::guard::PreparedSourceRecovery,
};

pub(super) fn apply(
    plan: &PreparedSourceRecovery,
    state: &State<'_>,
    owner: &mut LegacySourceOwner,
    grant: &mut MutationGrant,
) -> Result<(), FixedControlError> {
    if owner.binding != plan.before.binding
        || owner.commit != plan.before.commit
        || owner.record != plan.before.record
    {
        return Err(invalid(Problem::Changed));
    }
    plan.apply(
        state.scope.root,
        state.scope.gate,
        &owner.owner,
        &state.file,
        grant,
    )?;
    owner.commit = plan.commit;
    owner.record = plan.after;
    owner.state_stamp = FixedFileStamp::capture(&state.file, Kind::File)?;
    owner.pending_publication = false;
    Ok(())
}
