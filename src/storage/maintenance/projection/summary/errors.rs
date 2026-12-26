use crate::protocol::MaintenanceSummary;
use crate::storage::maintenance::collection::candidate::CandidateError;
use crate::storage::maintenance::collection::scheduler::DriverSnapshot;

use super::ControllerObservation;

pub(super) fn record(
    summary: &mut MaintenanceSummary,
    driver: &DriverSnapshot,
    observation: &ControllerObservation,
) {
    if let Some(error) = observation.error {
        summary.errors.push(
            match error {
                CandidateError::ResourceLimit => "maintenance memory ceiling reached",
                CandidateError::Io(_) => "maintenance filesystem observation failed",
                CandidateError::Stale => "maintenance target changed during preparation",
                CandidateError::InvalidEvidence => "maintenance evidence is invalid or unknown",
                CandidateError::Cancelled => "maintenance cancelled",
            }
            .into(),
        );
    }
    if let Some(failure) = driver.failure {
        summary
            .errors
            .push(format!("maintenance worker failed: {failure:?}"));
    }
}
