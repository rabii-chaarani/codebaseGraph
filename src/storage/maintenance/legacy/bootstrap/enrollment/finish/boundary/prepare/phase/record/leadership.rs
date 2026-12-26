use super::{Accepted, PreparedLegacyScope};
use crate::storage::locks::{FixedControlError, FixedControlProblem as Problem};
use {
    crate::storage::maintenance::legacy::bootstrap::enrollment::permission::claim::Claim,
    crate::storage::maintenance::legacy::bootstrap::enrollment::settlement::request::digest,
};
use {
    crate::storage::maintenance::legacy::guard::invalid,
    crate::storage::maintenance::legacy::guard::LegacyPhase,
};

pub(super) fn prepare(
    prepared: &PreparedLegacyScope,
    accepted: &mut Accepted,
    may_create: bool,
    confirmation: Option<&Claim<'_>>,
) -> Result<(), FixedControlError> {
    let record = &mut accepted.record;
    if !may_create && (!record.operator_pending || record.confirmation != digest(prepared)) {
        return Err(invalid(Problem::InvalidRecord));
    }
    if let Some(confirmation) = confirmation {
        record.operator_generation = confirmation.generation;
        record.confirmation = digest(prepared);
    }
    record.operator_pending = false;
    record.pending_source_stamp = None;
    record.phase = LegacyPhase::Preparing;
    record.version = accepted
        .commit
        .generation
        .checked_add(1)
        .ok_or_else(|| invalid(Problem::InvalidRecord))?;
    Ok(())
}
