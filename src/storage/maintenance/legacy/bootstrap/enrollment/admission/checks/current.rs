mod binding;
mod grant;

use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::MutationGrant;
use crate::storage::maintenance::collection::scheduler::LegacyQuiescenceConfirmation;
use crate::storage::maintenance::legacy::bootstrap::PreparedLegacyScope;

pub(super) fn verify(
    prepared: &mut PreparedLegacyScope,
    confirmation: Option<&LegacyQuiescenceConfirmation<'_>>,
    grant: &MutationGrant,
) -> Result<(), FixedControlError> {
    grant::require_capacity(grant)?;
    binding::require_binding(prepared, confirmation)
}
