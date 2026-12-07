use crate::storage::maintenance::collection::budget::MutationGrant;

use super::super::cancellation::LegacyMetadata;
use super::super::shared::Shared;
use super::super::{MaintenanceAdmission, MaintenanceDriver};
use super::Attempt;

mod callback;
mod claim;
mod confirmation;

pub(crate) use confirmation::LegacyQuiescenceConfirmation;

pub(super) fn run<A: MaintenanceAdmission, D: MaintenanceDriver>(
    shared: &Shared<A>,
    driver: &mut D,
    work: &D::Work,
    attempt: &Attempt,
    prepared_metadata: LegacyMetadata,
) -> callback::MutationResult {
    let requires_confirmation = driver.requires_legacy_confirmation(work);
    let mut grant = MutationGrant::start();
    let Some(_permit) = shared.admission.try_acquire() else {
        return callback::deferred();
    };

    let claim = claim::read(
        &mut shared.mailbox.lock(),
        attempt,
        requires_confirmation,
        prepared_metadata,
    );
    let Some(claim) = claim else {
        return callback::deferred();
    };
    callback::run(driver, work, attempt, &mut grant, claim)
}
