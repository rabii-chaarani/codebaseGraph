use crate::protocol::MaintenanceSummary;
use crate::storage::maintenance::collection::budget::MemoryReservation;
use crate::storage::maintenance::collection::scheduler::DriverSnapshot;

use super::super::observer::ControllerObservation;
use super::MaintenanceProjection;

mod attempt;
mod bytes;
mod errors;
mod reasons;
mod state;

fn from_snapshot(
    driver: &DriverSnapshot,
    observation: &ControllerObservation,
) -> MaintenanceSummary {
    let mut summary = state::from_snapshot(driver, observation);
    if let Some(measurement) = observation.measurement {
        summary.bytes = bytes::from_measurement(&measurement);
    }
    reasons::record(&mut summary, driver, observation);
    errors::record(&mut summary, driver, observation);
    summary.last_attempt = attempt::from_observation(observation);
    summary
}

impl MaintenanceProjection {
    pub(in crate::storage::maintenance) fn observed(
        driver: &DriverSnapshot,
        observation: &ControllerObservation,
        reservation: MemoryReservation,
    ) -> Self {
        Self {
            summary: from_snapshot(driver, observation),
            _reservation: Some(reservation),
            _emergency: None,
        }
    }
}
