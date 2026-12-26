use crate::protocol::MaintenanceSummary;
use {
    crate::storage::maintenance::collection::scheduler::DriverLiveness,
    crate::storage::maintenance::collection::scheduler::DriverSnapshot,
};

use super::ControllerObservation;

mod candidate;
mod measurements;

pub(super) fn record(
    summary: &mut MaintenanceSummary,
    driver: &DriverSnapshot,
    observation: &ControllerObservation,
) {
    summary.reasons.clear();
    if observation.legacy_binding {
        summary.reasons.push("legacy_quiescence_required".into());
    }
    if let Some(measurement) = &observation.measurement {
        measurements::record(&mut summary.reasons, measurement);
    }
    if observation.observed_at_unix_ms.is_none() {
        summary.reasons.push("maintenance_not_observed".into());
    }
    candidate::record(&mut summary.reasons, &observation.report);
    if !summary.observation_complete {
        summary
            .reasons
            .push("maintenance_observation_incomplete".into());
    }

    if driver.liveness == DriverLiveness::Stopped {
        summary.reasons.push("maintenance_stopped".into());
    }
}
