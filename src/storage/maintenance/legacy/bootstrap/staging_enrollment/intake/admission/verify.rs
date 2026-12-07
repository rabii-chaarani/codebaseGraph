use super::super::{AcceptedLegacyRootCohort, PreparedLegacyStagingScope};
use crate::storage::locks::{FixedControlError, FixedControlProblem as Problem};
use crate::storage::maintenance::collection::scheduler::LegacyQuiescenceConfirmation;
use crate::storage::maintenance::legacy::guard::invalid;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MutationGrant,
};

pub(super) fn current(
    prepared: &mut PreparedLegacyStagingScope,
    confirmation: Option<&LegacyQuiescenceConfirmation<'_>>,
    cohort: Option<&AcceptedLegacyRootCohort>,
    grant: &mut MutationGrant,
    memory: &CleanupMemory,
) -> Result<(), FixedControlError> {
    if let Some(cohort) = cohort {
        if prepared.cohort_scope != cohort.scope || !cohort.current(memory)? {
            return Err(invalid(Problem::Changed));
        }
    }
    grant.check()?;
    if !prepared.binding.is_current()?
        || confirmation.is_some_and(|proof| proof.binding_digest() != prepared.binding.digest())
    {
        return Err(invalid(Problem::Changed));
    }
    Ok(())
}
