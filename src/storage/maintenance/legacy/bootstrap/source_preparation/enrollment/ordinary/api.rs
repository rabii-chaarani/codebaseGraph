use super::{request::Request, run::prepare};
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::CleanupMemory;
use crate::storage::maintenance::legacy::guard::LegacyScopeKind;
use crate::storage::maintenance::lifecycle::admission::LegacyConfirmationSource;
use {
    crate::storage::maintenance::legacy::bootstrap::AcceptedLegacyRootCohort,
    crate::storage::maintenance::legacy::bootstrap::PreparedLegacyScope,
};

impl PreparedLegacyScope {
    pub(crate) fn prepare_enrollment_metadata(
        &mut self,
        request: Option<(u64, Option<LegacyConfirmationSource>)>,
        memory: &CleanupMemory,
    ) -> Result<(), FixedControlError> {
        let request = request.map(|(generation, source)| Request {
            mode: 1,
            generation,
            source,
        });
        prepare(self, request, memory)
    }

    pub(crate) fn prepare_enrollment_in_cohort(
        &mut self,
        cohort: &AcceptedLegacyRootCohort,
        memory: &CleanupMemory,
    ) -> Result<(), FixedControlError> {
        let source = match self.location.kind {
            LegacyScopeKind::DefaultDirect => cohort.default_source,
            _ => None,
        };
        let request = Request {
            mode: 2,
            generation: cohort.operator_generation,
            source,
        };
        prepare(self, Some(request), memory)
    }

    pub(crate) fn prepare_enrollment_automatic(
        &mut self,
        memory: &CleanupMemory,
    ) -> Result<(), FixedControlError> {
        prepare(
            self,
            Some(Request {
                mode: 3,
                generation: 0,
                source: None,
            }),
            memory,
        )
    }
}

enrollment_status!(PreparedLegacyScope);
