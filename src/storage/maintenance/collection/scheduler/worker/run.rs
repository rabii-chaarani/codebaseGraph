use std::time::Instant;

use super::super::shared::Shared;
use super::super::{DriverError, MaintenanceAdmission, MaintenanceDriver};
use super::{attempt, exit};

mod dispatch;
mod publication;

pub(super) fn driver_loop<A: MaintenanceAdmission, D: MaintenanceDriver>(
    shared: &Shared<A>,
    driver: &mut D,
) {
    let origin = Instant::now();
    while let Some(attempt) = dispatch::next(&shared.mailbox, &origin) {
        let completion = attempt::perform(shared, driver, &attempt);
        driver.completed(completion.outcome);
        let desired_binding = driver.desired_binding();
        let source_payloads_parked = driver.source_payloads_parked();
        publication::record(
            &mut shared.mailbox.lock(),
            &shared.mailbox.wake,
            &attempt,
            &origin,
            completion.outcome,
            desired_binding,
            source_payloads_parked,
        );
        if completion.panicked {
            exit::fail(&shared.mailbox, DriverError::Panicked);
            return;
        }
    }
}
