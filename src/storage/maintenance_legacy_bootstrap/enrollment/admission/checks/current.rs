mod binding;
mod grant;

use crate::storage::locks::FixedControlError;
use crate::storage::maintenance_budget::MutationGrant;
use crate::storage::maintenance_legacy_bootstrap::PreparedLegacyScope;
use crate::storage::maintenance_scheduler::LegacyQuiescenceConfirmation;

pub(super) fn verify(
    prepared: &mut PreparedLegacyScope,
    confirmation: Option<&LegacyQuiescenceConfirmation<'_>>,
    grant: &MutationGrant,
) -> Result<(), FixedControlError> {
    grant::require_capacity(grant)?;
    binding::require_binding(prepared, confirmation)
}
