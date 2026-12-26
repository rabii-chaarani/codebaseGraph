mod binding;
mod grant;

use crate::storage::{
    locks::FixedControlError,
    maintenance::{
        collection::{budget::MutationGrant, scheduler::LegacyQuiescenceConfirmation},
        legacy::bootstrap::PreparedLegacyScope,
    },
};

pub(super) fn verify(
    prepared: &mut PreparedLegacyScope,
    confirmation: Option<&LegacyQuiescenceConfirmation<'_>>,
    grant: &MutationGrant,
) -> Result<(), FixedControlError> {
    grant::require_capacity(grant)?;
    binding::require_binding(prepared, confirmation)
}
