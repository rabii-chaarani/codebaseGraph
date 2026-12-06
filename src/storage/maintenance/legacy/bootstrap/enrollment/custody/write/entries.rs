use crate::storage::locks::{
    FixedControlError, FixedControlKind as Kind, FixedControlProblem as Problem,
};
use crate::storage::maintenance::legacy::guard::invalid;
use {
    crate::storage::maintenance::legacy::bootstrap::entry::capture as capture_entry,
    crate::storage::maintenance::legacy::bootstrap::entry::Entry,
    crate::storage::maintenance::legacy::bootstrap::PreparedLegacyScope,
};

pub(super) struct Controls {
    pub(super) gate: Entry,
    pub(super) state: Entry,
    pub(super) owner: Entry,
}

pub(super) fn capture(
    prepared: &mut PreparedLegacyScope,
    may_create: bool,
) -> Result<Controls, FixedControlError> {
    let scratch = &mut prepared.captured.scratch;
    let paths = &prepared.paths.controls;
    let gate = capture_entry(&paths[0], Kind::File, true, scratch)?;
    let state = capture_entry(&paths[1], Kind::File, true, scratch)?;
    let owner = capture_entry(&paths[2], Kind::File, true, scratch)?;
    if (gate.stamp.is_none() || state.stamp.is_none() || owner.stamp.is_none()) && !may_create {
        return Err(invalid(Problem::InvalidRecord));
    }
    Ok(Controls { gate, state, owner })
}
