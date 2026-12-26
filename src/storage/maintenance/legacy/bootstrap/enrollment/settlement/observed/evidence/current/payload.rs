use super::{PreparedLegacyScope, Record};
use crate::storage::locks::{FixedControlError, FixedControlProblem as Problem};
use crate::storage::maintenance::legacy::guard::invalid;

pub(super) fn verify(
    prepared: &PreparedLegacyScope,
    record: &Record,
) -> Result<(), FixedControlError> {
    let entries = &prepared.captured.entries;
    if record.database.map(|stamp| stamp.identity())
        != entries[4].stamp.map(|stamp| stamp.identity())
        || record.manifest.map(|stamp| stamp.identity())
            != entries[5].stamp.map(|stamp| stamp.identity())
    {
        return Err(invalid(Problem::Changed));
    }
    Ok(())
}
