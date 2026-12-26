use std::panic::{catch_unwind, AssertUnwindSafe};
use std::thread::Result as UnwindResult;

use crate::storage::maintenance::collection::budget::MutationGrant;

use super::super::super::{AttemptOutcome, DriverError, MaintenanceDriver};
use super::claim::Claim;
use super::{Attempt, LegacyQuiescenceConfirmation};

pub(in crate::storage::maintenance::collection::scheduler::worker) type MutationResult =
    UnwindResult<Result<AttemptOutcome, DriverError>>;

pub(super) fn run<D: MaintenanceDriver>(
    driver: &mut D,
    work: &D::Work,
    attempt: &Attempt,
    grant: &mut MutationGrant,
    claim: Claim,
) -> MutationResult {
    if grant.check().is_err() {
        return deferred();
    }
    let confirmation = claim.confirmed.then(|| {
        LegacyQuiescenceConfirmation::issued(&attempt.binding, &attempt.generation, claim.source)
    });
    catch_unwind(AssertUnwindSafe(|| {
        driver.mutate(work, grant, confirmation.as_ref())
    }))
}

pub(super) fn deferred() -> MutationResult {
    Ok(Ok(AttemptOutcome::Deferred))
}
