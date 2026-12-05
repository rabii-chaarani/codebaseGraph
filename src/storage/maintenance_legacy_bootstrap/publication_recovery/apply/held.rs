use super::state::State;
use crate::storage::locks::{
    FixedControlError, FixedControlKind as Kind, FixedControlProblem as Problem, FixedFileStamp,
};
use crate::storage::maintenance_budget::MutationGrant;
use crate::storage::maintenance_legacy_bootstrap::LegacySourceOwner;
use crate::storage::maintenance_legacy_guard::{invalid, PreparedSourceRecovery};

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
