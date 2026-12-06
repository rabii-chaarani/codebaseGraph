use super::{AcceptedLegacyRootCohort, CleanupMemory, FixedControlError, PreparedLegacyScope};
use crate::storage::maintenance::legacy::guard::LegacyPhase;

pub(super) fn matches(
    prepared: &PreparedLegacyScope,
    cohort: &AcceptedLegacyRootCohort,
    memory: &CleanupMemory,
) -> Result<bool, FixedControlError> {
    Ok(cohort.current(memory)?
        && cohort.default_source.is_some()
        && (cohort.default_source == prepared.confirmation_source
            || prepared.observation.as_ref().is_some_and(|observation| {
                let record = &observation.observed.record;
                record.phase == LegacyPhase::Active
                    && record.operator_pending
                    && record.root_default_source == cohort.default_source
                    && record.operator_generation == cohort.operator_generation
            })))
}
