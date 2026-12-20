mod cohort;
mod current;
mod recovery;

use crate::storage::{
    locks::FixedControlError,
    maintenance::{
        collection::{
            budget::{CleanupMemory, MutationGrant},
            scheduler::LegacyQuiescenceConfirmation,
        },
        legacy::bootstrap::{AcceptedLegacyRootCohort, PreparedLegacyScope},
    },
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
