use crate::storage::locks::{FixedControlError, FixedControlProblem as Problem};
use crate::storage::maintenance::legacy::bootstrap::enrollment::permission::claim::Claim;
use {
    crate::storage::maintenance::legacy::guard::invalid,
    crate::storage::maintenance::legacy::guard::LegacyScopeKind,
    crate::storage::maintenance::legacy::guard::SourceCreationCapsule,
};

pub(super) fn verify(
    kind: LegacyScopeKind,
    claim: &Claim<'_>,
    capsule: &SourceCreationCapsule,
) -> Result<(), FixedControlError> {
    if capsule.mode != 1 || capsule.permission.operator_generation != claim.generation {
        return Err(invalid(Problem::Changed));
    }
    if matches!(
        kind,
        LegacyScopeKind::ManagedAdministration | LegacyScopeKind::DefaultDirect
    ) && capsule.permission.root_default_source != claim.source.copied()
    {
        return Err(invalid(Problem::Changed));
    }
    Ok(())
}
