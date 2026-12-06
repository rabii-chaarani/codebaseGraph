use crate::storage::locks::{FixedControlError, FixedControlProblem as Problem};
use {
    crate::storage::maintenance::legacy::guard::invalid,
    crate::storage::maintenance::legacy::guard::LegacyPhase,
    crate::storage::maintenance::legacy::guard::Record,
};

pub(super) fn prepare(after: &mut Record, before_version: u64) -> Result<(), FixedControlError> {
    after.phase = LegacyPhase::Preparing;
    after.operator_pending = false;
    after.pending_source_stamp = None;
    after.version = before_version
        .checked_add(1)
        .ok_or_else(|| invalid(Problem::InvalidRecord))?;
    Ok(())
}
