mod cohort;
mod current;
mod recovery;

use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::scheduler::LegacyQuiescenceConfirmation;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MutationGrant,
};
use {
    crate::storage::maintenance::legacy::bootstrap::AcceptedLegacyRootCohort,
    crate::storage::maintenance::legacy::bootstrap::PreparedLegacyScope,
};

pub(super) fn verify(
    prepared: &mut PreparedLegacyScope,
    confirmation: Option<&LegacyQuiescenceConfirmation<'_>>,
    cohort: Option<&AcceptedLegacyRootCohort>,
    automatic: bool,
    grant: &mut MutationGrant,
    memory: &CleanupMemory,
) -> Result<(), FixedControlError> {
    recovery::ready(prepared, automatic, grant, memory)?;
    cohort::require_current(prepared, cohort, memory)?;
    current::verify(prepared, confirmation, grant)
}
