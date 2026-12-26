use super::RootGuards;
use crate::storage::locks::{
    open_fixed_control, FixedControlError, FixedControlKind as Kind, RootedDirectory,
};
use crate::storage::maintenance::collection::budget::MutationGrant;
use {
    crate::storage::maintenance::legacy::bootstrap::closed_effect::gate,
    crate::storage::maintenance::legacy::bootstrap::lock_entry,
    crate::storage::maintenance::legacy::bootstrap::LegacySourceOwner,
    crate::storage::maintenance::legacy::bootstrap::PreparedLegacyScope,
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
