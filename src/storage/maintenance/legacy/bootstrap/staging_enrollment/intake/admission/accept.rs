use super::super::{AcceptedLegacyRootCohort, PreparedLegacyStagingScope};
use super::Permission;
use crate::storage::locks::{FixedControlError, FixedControlProblem as Problem};
use crate::storage::maintenance::collection::scheduler::LegacyQuiescenceConfirmation;
use crate::storage::maintenance::legacy::guard::invalid;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MutationGrant,
};

pub(in crate::storage::maintenance::legacy::bootstrap::staging_enrollment) fn accept(
    prepared: &mut PreparedLegacyStagingScope,
    confirmation: Option<&LegacyQuiescenceConfirmation<'_>>,
    cohort: Option<&AcceptedLegacyRootCohort>,
    grant: &mut MutationGrant,
    memory: &CleanupMemory,
) -> Result<Permission, FixedControlError> {
    if prepared.publication_recovery_pending() {
        prepared.recover_publication(None, grant, memory)?;
        prepared.enrollment_waiting = true;
        return Err(invalid(Problem::Busy));
    }
    super::verify::current(prepared, confirmation, cohort, grant, memory)?;
    Ok(Permission {
        confirmation: confirmation.map(|proof| proof.generation()),
        cohort: cohort.map(|proof| proof.operator_generation),
    })
}
