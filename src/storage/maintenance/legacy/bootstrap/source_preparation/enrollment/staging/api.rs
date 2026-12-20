use super::{run::prepare, Request};
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::CleanupMemory;
#[cfg(test)]
type MetadataRequest = (
    u64,
    Option<crate::storage::maintenance::lifecycle::admission::LegacyConfirmationSource>,
);
use {
    crate::storage::maintenance::legacy::bootstrap::AcceptedLegacyRootCohort,
    crate::storage::maintenance::legacy::bootstrap::PreparedLegacyStagingScope,
};

impl PreparedLegacyStagingScope {
    #[cfg(test)]
    pub(crate) fn prepare_enrollment_metadata(
        &mut self,
        request: Option<MetadataRequest>,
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
}

enrollment_status!(PreparedLegacyStagingScope);
