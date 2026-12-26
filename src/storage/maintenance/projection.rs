use crate::protocol::MaintenanceSummary;
use crate::storage::maintenance::collection::budget::MemoryReservation;

use super::observer::EmergencyProjection;

mod fallback;
mod summary;

pub(crate) struct MaintenanceProjection {
    pub(crate) summary: MaintenanceSummary,
    _reservation: Option<MemoryReservation>,
    _emergency: Option<EmergencyProjection>,
}
