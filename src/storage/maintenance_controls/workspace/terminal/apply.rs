use super::FixedControlError;
use crate::storage::maintenance_admission::EpochAdvance;
use crate::storage::maintenance_budget::MutationGrant;
use crate::storage::maintenance_controls::{PreparedTerminalWorkspace, TerminalWorkspaceLease};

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
    let _frame = hold::frame(&prepared.frame, &mut prepared.scratch, grant)?;
    let _barrier = prepared
        .barrier
        .as_ref()
        .map(|barrier| hold::frame(barrier, &mut prepared.scratch, grant))
        .transpose()?;
    let directory = hold::directory(prepared, grant)?;
    effect::run(prepared, &directory, grant, effect_entries, apply)
}
