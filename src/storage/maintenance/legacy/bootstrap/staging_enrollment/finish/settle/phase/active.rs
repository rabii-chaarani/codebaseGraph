use super::{Permission, PreparedLegacyStagingScope};
use crate::storage::locks::{FixedControlError, FixedControlProblem as Problem};
use {
    crate::storage::maintenance::legacy::guard::invalid,
    crate::storage::maintenance::legacy::guard::LegacyPhase,
    crate::storage::maintenance::legacy::guard::Record,
};

pub(super) fn make_preparing(
    prepared: &PreparedLegacyStagingScope,
    permission: &Permission,
    record: &mut Record,
) -> Result<(), FixedControlError> {
    if record.operator_pending
        && permission.confirmation.is_none()
        && record.pending_source_stamp != Some(prepared.staging_stamp)
    {
        return Err(invalid(Problem::Changed));
    }
    if !permission.permits_creation()
        && (!record.operator_pending || record.confirmation != prepared.binding.digest())
    {
        return Err(invalid(Problem::InvalidRecord));
    }
    if let Some(generation) = permission.confirmation {
        record.operator_generation = generation;
        record.confirmation = prepared.binding.digest();
    }
    record.operator_pending = false;
    record.pending_source_stamp = None;
    record.phase = LegacyPhase::Preparing;
    record.version = record
        .version
        .checked_add(1)
        .ok_or_else(|| invalid(Problem::InvalidRecord))?;
    record.job = prepared.job;
    Ok(())
}
