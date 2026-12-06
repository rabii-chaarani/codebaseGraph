use super::ObservedScope;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::CleanupMemory;
use {
    crate::storage::maintenance::legacy::bootstrap::reopen_legacy_source_owner,
    crate::storage::maintenance::legacy::bootstrap::AcceptedLegacyRootCohort,
    crate::storage::maintenance::legacy::bootstrap::LegacySourceOwner,
};

impl ObservedScope {
    pub(in super::super) fn reopen_owner(
        &mut self,
        memory: &CleanupMemory,
    ) -> Result<Option<LegacySourceOwner>, FixedControlError> {
        self.version
            .map(|version| reopen_legacy_source_owner(&mut self.scope, &version, memory))
            .transpose()
    }

    pub(in super::super) fn prepare_enrollment(
        &mut self,
        cohort: Option<&AcceptedLegacyRootCohort>,
        automatic: bool,
        memory: &CleanupMemory,
    ) -> Result<(), FixedControlError> {
        if self.recovering {
            return Ok(());
        }
        if let Some(cohort) = cohort {
            self.scope.prepare_enrollment_in_cohort(cohort, memory)?;
        } else if automatic {
            self.scope.prepare_enrollment_automatic(memory)?;
        }
        Ok(())
    }
}
