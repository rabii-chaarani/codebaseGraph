use super::{FileIdentity, FixedControlError, PreparedLegacyScope, Record};
use crate::storage::locks::FixedControlProblem as Problem;
use crate::storage::maintenance::legacy::guard::invalid;

pub(super) fn update(
    prepared: &PreparedLegacyScope,
    root_use: FileIdentity,
    after: &mut Record,
) -> Result<(), FixedControlError> {
    let location = &prepared.location;
    let captured = &prepared.captured;
    let entries = &captured.entries;
    after.member = entries[3]
        .stamp
        .ok_or_else(|| invalid(Problem::Changed))?
        .identity();
    after.member_name = location.member_name;
    after.member_len = location.member_len;
    after.cache = entries[2].stamp.unwrap().identity();
    after.database = entries[4].stamp;
    after.manifest = entries[5].stamp;
    after.root_use = root_use;
    after.job = captured.job;
    Ok(())
}
