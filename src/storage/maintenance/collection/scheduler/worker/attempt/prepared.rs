use std::panic::{catch_unwind, AssertUnwindSafe};

use super::super::super::cancellation::LegacyMetadata;
use super::super::super::shared::Shared;
use super::super::super::{Cancellation, MaintenanceAdmission, MaintenanceDriver};
use super::super::mutation;
use super::{Attempt, Completion};

pub(super) fn perform<A: MaintenanceAdmission, D: MaintenanceDriver>(
    shared: &Shared<A>,
    driver: &mut D,
    work: &mut D::Work,
    attempt: &Attempt,
    cancellation: &Cancellation<'_>,
    prepared_metadata: LegacyMetadata,
) -> Completion {
    // This scope owns neither bulk work nor the claimed pin after execution.
    let result = mutation::run(shared, driver, work, attempt, prepared_metadata);
    let source = shared.mailbox.lock().claimed_source.take();
    drop(source);
    let completion = Completion::from_callback(result);
    if completion.panicked {
        return completion;
    }
    Completion::from_callback(catch_unwind(AssertUnwindSafe(|| {
        driver.finish(work, completion.outcome, cancellation, &shared.memory)
    })))
}

pub(super) fn after_disposal<A, D: MaintenanceDriver>(
    shared: &Shared<A>,
    driver: &mut D,
    cancellation: &Cancellation<'_>,
    completion: Completion,
) -> Completion {
    if completion.panicked {
        return completion;
    }
    Completion::from_callback(catch_unwind(AssertUnwindSafe(|| {
        driver.after_disposal(completion.outcome, cancellation, &shared.memory)
    })))
}
