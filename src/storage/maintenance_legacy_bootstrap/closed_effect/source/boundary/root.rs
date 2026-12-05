use super::RootGuards;
use crate::storage::locks::{
    open_fixed_control, FixedControlError, FixedControlKind as Kind, RootedDirectory,
};
use crate::storage::maintenance_budget::MutationGrant;
use crate::storage::maintenance_legacy_bootstrap::{
    closed_effect::gate, lock_entry, LegacySourceOwner, PreparedLegacyScope,
};

pub(super) fn lock(
    prepared: &mut PreparedLegacyScope,
    owner: &LegacySourceOwner,
    root: &RootedDirectory,
    grant: &mut MutationGrant,
) -> Result<RootGuards, FixedControlError> {
    let scratch = &mut prepared.captured.scratch;
    let (writer, _) = lock_entry(
        &prepared.location.writer,
        prepared.captured.entries[6],
        root,
        scratch,
        grant,
    )?;
    let gate = gate::exclusive(&prepared.paths.controls[0], scratch)?;
    let state = open_fixed_control(&prepared.paths.controls[1], Kind::File, true, scratch)?;
    owner.matches_current_files(root, gate.file(), &state)?;
    Ok(RootGuards {
        _state: state,
        gate,
        writer,
    })
}
