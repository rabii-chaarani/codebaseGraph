mod source;

use super::{Permission, PreparedLegacyScope};
use crate::storage::locks::{FixedControlError, FixedControlProblem as Problem};
use {
    crate::storage::maintenance::legacy::guard::invalid,
    crate::storage::maintenance::legacy::guard::LegacyPhase,
    crate::storage::maintenance::legacy::guard::LegacyScopeKind,
    crate::storage::maintenance::legacy::guard::Observation,
};

pub(super) fn verify(
    prepared: &PreparedLegacyScope,
    permission: &Permission<'_>,
    observed: &Observation,
) -> Result<(), FixedControlError> {
    let direct = prepared.location.kind == LegacyScopeKind::DefaultDirect;
    if direct && permission.confirmation.is_some() {
        source::verify(prepared, observed)?;
    }
    let needs_pending = permission.automatic || direct && permission.cohort.is_some();
    if needs_pending
        && observed.record.phase == LegacyPhase::Active
        && !observed.record.operator_pending
    {
        return Err(invalid(Problem::Changed));
    }
    Ok(())
}
