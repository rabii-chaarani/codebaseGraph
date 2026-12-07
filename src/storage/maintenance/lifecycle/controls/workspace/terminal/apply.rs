use super::{FixedControlError, PreparedTerminalWorkspace, TerminalWorkspaceLease};
use crate::storage::maintenance::collection::budget::MutationGrant;
use crate::storage::maintenance::lifecycle::admission::EpochAdvance;

mod effect;
mod hold;

pub(crate) fn with_terminal_workspace(
    prepared: &mut PreparedTerminalWorkspace,
    grant: &mut MutationGrant,
    effect_entries: usize,
    apply: &mut impl FnMut(
        &TerminalWorkspaceLease<'_>,
        &mut MutationGrant,
    ) -> Result<(), FixedControlError>,
) -> Result<EpochAdvance, FixedControlError> {
    let _gate = hold::startup_gate(prepared, grant)?;
    let _frame = prepared.frame.lock(&mut prepared.scratch, grant)?;
    let _barrier = prepared
        .barrier
        .as_ref()
        .map(|barrier| barrier.lock(&mut prepared.scratch, grant))
        .transpose()?;
    let directory = hold::directory(prepared, grant)?;
    effect::run(prepared, &directory, grant, effect_entries, apply)
}
