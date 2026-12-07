use crate::storage::locks::{FixedControlError, FixedControlProblem as Problem};
use crate::storage::maintenance::collection::scheduler::LegacyQuiescenceConfirmation;
use crate::storage::maintenance::legacy::bootstrap::PreparedLegacyScope;
use {
    crate::storage::maintenance::legacy::guard::invalid,
    crate::storage::maintenance::legacy::guard::LegacyScopeKind,
};

pub(super) fn require_binding(
    prepared: &mut PreparedLegacyScope,
    confirmation: Option<&LegacyQuiescenceConfirmation<'_>>,
) -> Result<(), FixedControlError> {
    if !prepared.binding.is_current()? {
        return Err(invalid(Problem::Changed));
    }
    let Some(confirmation) = confirmation else {
        return Ok(());
    };
    if confirmation.binding_digest() != prepared.binding.digest() {
        return Err(invalid(Problem::Changed));
    }
    if prepared.location.kind == LegacyScopeKind::DefaultDirect
        && confirmation.source() != prepared.confirmation_source.as_ref()
    {
        return Err(invalid(Problem::Changed));
    }
    Ok(())
}
