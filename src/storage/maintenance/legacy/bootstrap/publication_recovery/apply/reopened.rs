use super::state::State;
use crate::storage::locks::{FixedControlError, FixedControlScratch};
use crate::storage::maintenance::collection::budget::MutationGrant;
use crate::storage::maintenance::legacy::bootstrap::publication_recovery::gate;
use crate::storage::maintenance::legacy::guard::PreparedSourceRecovery;

pub(super) fn apply(
    plan: &PreparedSourceRecovery,
    state: &State<'_>,
    scratch: &mut FixedControlScratch,
    grant: &mut MutationGrant,
) -> Result<(), FixedControlError> {
    let owner = gate::open(state.owner_path, scratch)?;
    plan.apply(
        state.scope.root,
        state.scope.gate,
        &owner,
        &state.file,
        grant,
    )
}
