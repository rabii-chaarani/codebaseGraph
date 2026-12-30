use crate::protocol::MaintenanceSummary;
use crate::storage::maintenance::collection::budget::CleanupMemory;
use crate::storage::maintenance::collection::scheduler::DriverError;

use super::super::observer::{EmergencyProjection, PROJECTION_BYTES};
use super::super::MAINTENANCE_MEMORY_BYTES;
use super::MaintenanceProjection;

impl MaintenanceProjection {
    pub(crate) fn unavailable(error: DriverError) -> Self {
        let memory = CleanupMemory::new(MAINTENANCE_MEMORY_BYTES).ok();
        let reservation = memory
            .as_ref()
            .and_then(|memory| memory.reserve(PROJECTION_BYTES).ok());
        let mut summary = MaintenanceSummary::default();
        summary
            .reasons
            .insert(0, "maintenance_initialization_failed".into());
        summary
            .errors
            .push(format!("maintenance unavailable: {error:?}"));
        Self {
            summary,
            _reservation: reservation,
            _emergency: None,
        }
    }

    pub(in crate::storage::maintenance) fn limited(
        requested: bool,
        emergency: EmergencyProjection,
    ) -> Self {
        let mut summary = MaintenanceSummary {
            requested,
            ..MaintenanceSummary::default()
        };
        summary
            .reasons
            .push("maintenance_projection_resource_limit".into());
        summary
            .errors
            .push("maintenance memory ceiling reached while reporting".into());
        Self {
            summary,
            _reservation: None,
            _emergency: Some(emergency),
        }
    }
}
