use super::super::{AcceptedLegacyRootCohort, PreparedLegacyStagingScope};
use crate::storage::locks::{FixedControlError, FixedControlProblem as Problem};
use crate::storage::maintenance_budget::{CleanupMemory, MutationGrant};
use crate::storage::maintenance_legacy_guard::invalid;
use crate::storage::maintenance_scheduler::LegacyQuiescenceConfirmation;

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
