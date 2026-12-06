use super::super::{Permission, PreparedLegacyStagingScope};
use crate::storage::locks::{
    FixedControlError, FixedControlKind as Kind, FixedControlProblem as Problem,
};
use crate::storage::maintenance::legacy::guard::invalid;
use {
    crate::storage::maintenance::legacy::bootstrap::entry::capture as capture_entry,
    crate::storage::maintenance::legacy::bootstrap::entry::Entry,
};

pub(in crate::storage::maintenance::legacy::bootstrap::staging_enrollment::intake::custody) struct Entries
{
    pub(in crate::storage::maintenance::legacy::bootstrap::staging_enrollment::intake::custody) gate:
        Entry,
    pub(in crate::storage::maintenance::legacy::bootstrap::staging_enrollment::intake::custody) state:
        Entry,
    pub(in crate::storage::maintenance::legacy::bootstrap::staging_enrollment::intake::custody) owner:
        Entry,
}

pub(in crate::storage::maintenance::legacy::bootstrap::staging_enrollment::intake::custody) fn capture(
    prepared: &mut PreparedLegacyStagingScope,
    permission: &Permission,
) -> Result<Entries, FixedControlError> {
    let scratch = &mut prepared.scratch;
    let gate = capture_entry(&prepared.paths[0], Kind::File, true, scratch)?;
    let state = capture_entry(&prepared.paths[1], Kind::File, true, scratch)?;
    let owner = capture_entry(&prepared.paths[2], Kind::File, true, scratch)?;
    if (state.stamp.is_none() || owner.stamp.is_none()) && !permission.permits_creation() {
        return Err(invalid(Problem::InvalidRecord));
    }
    Ok(Entries { gate, state, owner })
}
