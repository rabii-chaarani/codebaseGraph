use super::super::super::cancellation::LegacyMetadata;
use super::super::super::shared::Shared;
use super::super::super::{AttemptOutcome, Cancellation, MaintenanceAdmission, MaintenanceDriver};
use super::{prepared, Attempt, Completion};

pub(super) fn run<A: MaintenanceAdmission, D: MaintenanceDriver>(
    shared: &Shared<A>,
    driver: &mut D,
    attempt: &Attempt,
    cancellation: &Cancellation<'_>,
    prepared_legacy_metadata: LegacyMetadata,
) -> Completion {
    match driver.prepare(attempt.binding, cancellation, &shared.memory) {
        Err(_) | Ok(None) if cancellation.is_cancelled() => {
            Completion::new(AttemptOutcome::Cancelled)
        }
        Err(error) => Completion::new(AttemptOutcome::Failed(error)),
        Ok(None) => Completion::new(AttemptOutcome::Complete),

        Ok(Some(mut work)) => {
            let completion = prepared::perform(
                shared,
                driver,
                &mut work,
                attempt,
                cancellation,
                prepared_legacy_metadata,
            );
            drop(work);
            prepared::after_disposal(shared, driver, cancellation, completion)
        }
    }
}
