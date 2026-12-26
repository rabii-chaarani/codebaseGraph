use crate::storage::locks::{FixedControlError, FixedControlProblem as Problem};
use crate::storage::maintenance::legacy::guard::{invalid, LegacyPhase, Record};

pub(super) fn removed(mut record: Record) -> Result<Record, FixedControlError> {
    record.phase = LegacyPhase::Removed;
    record.version = record
        .version
        .checked_add(1)
        .ok_or_else(|| invalid(Problem::InvalidRecord))?;
    Ok(record)
}
