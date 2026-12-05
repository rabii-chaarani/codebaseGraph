mod cohort;
mod current;
mod recovery;

use crate::storage::locks::FixedControlError;
use crate::storage::maintenance_budget::{CleanupMemory, MutationGrant};
use crate::storage::maintenance_legacy_bootstrap::{AcceptedLegacyRootCohort, PreparedLegacyScope};
use crate::storage::maintenance_scheduler::LegacyQuiescenceConfirmation;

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
