use super::{run::prepare, Request};
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::CleanupMemory;
#[cfg(test)]
use crate::storage::maintenance::lifecycle::admission::LegacyConfirmationSource;
use {
    crate::storage::maintenance::legacy::bootstrap::AcceptedLegacyRootCohort,
    crate::storage::maintenance::legacy::bootstrap::PreparedLegacyStagingScope,
};

impl PreparedLegacyStagingScope {
    #[cfg(test)]
    pub(crate) fn prepare_enrollment_metadata(
        &mut self,
        request: Option<(u64, Option<LegacyConfirmationSource>)>,
        memory: &CleanupMemory,
    ) -> Result<(), FixedControlError> {
        let request = request.map(|(generation, _)| Request {
            mode: 1,
            generation,
        });
        prepare(self, request, memory)
    }

    pub(crate) fn prepare_enrollment_in_cohort(
        &mut self,
        cohort: &AcceptedLegacyRootCohort,
        memory: &CleanupMemory,
    ) -> Result<(), FixedControlError> {
        let request = Request {
            mode: 2,
            generation: cohort.operator_generation,
        };
        prepare(self, Some(request), memory)
    }

    pub(crate) fn refresh_enrollment_preparation(
        &mut self,
        memory: &CleanupMemory,
    ) -> Result<(), FixedControlError> {
        prepare(self, None, memory)
    }

    pub(crate) fn enrollment_pending(&self) -> bool {
        self.enrollment_waiting || self.birth.as_ref().is_some_and(|birth| birth.pending)
    }
}
