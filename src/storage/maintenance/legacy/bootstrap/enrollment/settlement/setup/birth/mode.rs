mod operator;

use super::Permission;
use crate::storage::locks::{FixedControlError, FixedControlProblem as Problem};
use {
    crate::storage::maintenance::legacy::guard::invalid,
    crate::storage::maintenance::legacy::guard::LegacyScopeKind,
    crate::storage::maintenance::legacy::guard::SourceCreationCapsule,
};

pub(super) fn verify(
    kind: LegacyScopeKind,
    permission: &Permission<'_>,
    capsule: &SourceCreationCapsule,
) -> Result<(), FixedControlError> {
    if let Some(confirmation) = &permission.confirmation {
        return operator::verify(kind, confirmation, capsule);
    }
    let mode = match (permission.automatic, permission.cohort.is_some()) {
        (true, _) => 3,
        (false, true) => 2,
        (false, false) => return Err(invalid(Problem::InvalidRecord)),
    };
    if capsule.mode != mode {
        return Err(invalid(Problem::Changed));
    }
    Ok(())
}
