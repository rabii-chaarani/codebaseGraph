use crate::storage::locks::{FixedControlError, FixedControlProblem as Problem};
use {
    crate::storage::maintenance::legacy::guard::invalid,
    crate::storage::maintenance::legacy::guard::LegacyPhase,
    crate::storage::maintenance::legacy::guard::Record,
};

pub(super) fn next(mut record: Record, phase: LegacyPhase) -> Result<Record, FixedControlError> {
    record.version = record
        .version
        .checked_add(1)
        .ok_or_else(|| invalid(Problem::InvalidRecord))?;
    record.phase = phase;
    record.operator_pending = false;
    record.pending_source_stamp = None;
    Ok(record)
}
