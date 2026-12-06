use super::super::shared::Shared;
use super::super::{AttemptOutcome, Cancellation, MaintenanceAdmission, MaintenanceDriver};
use super::Attempt;

mod demand;
mod outcome;
mod preparation;
mod prepared;

pub(super) fn perform<A: MaintenanceAdmission, D: MaintenanceDriver>(
    shared: &Shared<A>,
    driver: &mut D,
    attempt: &Attempt,
) -> Completion {
    let is_cancelled = || attempt.cancelled(&shared.mailbox.lock());
    let legacy_interest = || attempt.confirmation_pending(&shared.mailbox.lock());
    let legacy_metadata = || attempt.confirmation_metadata(&shared.mailbox.lock());
    let cancellation = Cancellation {
        check: &is_cancelled,
        legacy_interest: &legacy_interest,
        legacy_metadata: &legacy_metadata,
    };
    let prepared_legacy_metadata = legacy_metadata();

    preparation::run(
        shared,
        driver,
        attempt,
        &cancellation,
        prepared_legacy_metadata,
    )
}

pub(super) struct Completion {
    pub(super) outcome: AttemptOutcome,
    pub(super) panicked: bool,
}
