use crate::protocol::MaintenanceSummary;
use crate::storage::maintenance::collection::scheduler::DriverSnapshot;

use super::super::super::time::controller_unix_ms;
use super::ControllerObservation;

pub(super) fn from_snapshot(
    driver: &DriverSnapshot,
    observation: &ControllerObservation,
) -> MaintenanceSummary {
    MaintenanceSummary {
        requested: driver.requested,
        running: driver.running,
        pending: driver.pending
            || observation.report.pending
            || observation.report.unknown
            || observation.observed_at_unix_ms.is_none()
            || observation.error.is_some(),
        observed_at_unix_ms: observation.observed_at_unix_ms,
        observation_age_ms: observation
            .observed_at_unix_ms
            .map(|at| controller_unix_ms().saturating_sub(at)),
        observation_complete: observation.observed_at_unix_ms.is_some()
            && observation.report.observations_complete
            && observation.report.checked_categories == u8::MAX,
        measurement_complete: observation
            .measurement
            .is_some_and(|measurement| measurement.complete),
        ..MaintenanceSummary::default()
    }
}
