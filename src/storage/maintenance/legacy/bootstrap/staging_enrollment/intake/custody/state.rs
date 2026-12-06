use super::PreparedLegacyStagingScope;
use crate::storage::locks::{
    open_fixed_control, FixedControlError, FixedControlKind as Kind, RootedDirectory,
};
use crate::storage::maintenance::collection::budget::MutationGrant;
use crate::storage::maintenance::legacy::bootstrap::Entry;
use crate::storage::maintenance::legacy::guard::STAGING_STATE;
use std::fs::File;

pub(super) fn open(
    prepared: &mut PreparedLegacyStagingScope,
    entry: Entry,
    root: &RootedDirectory,
    grant: &mut MutationGrant,
) -> Result<(File, bool), FixedControlError> {
    grant.take_entry()?;
    if let Some(stamp) = entry.stamp {
        let file = open_fixed_control(&prepared.paths[1], Kind::File, true, &mut prepared.scratch)?;
        stamp.recheck(&file)?;
        return Ok((file, false));
    }
    Ok((root.create_new(STAGING_STATE)?, true))
}
