use std::sync::{Arc, Condvar, Mutex};

use crate::storage::maintenance::collection::budget::MemoryReservation;

mod access;
mod emergency;
mod init;
mod snapshot;

pub(super) use snapshot::ControllerObservation;

// Fixed source bounds: <=80 static reasons (each <=64 bytes), <=2 fixed-code
// errors (each <=128 bytes), 16 byte buckets and one fixed attempt. 256 KiB
// conservatively covers the DTO, Value/BTree nodes, structured wrapper and block
// rendering copies simultaneously. Normal graph/application payload is caller
// output, not maintenance working memory. The guard survives private formatting
// and serialization and ends at the public owned-response handoff.
pub(super) const PROJECTION_BYTES: usize = 256 * 1024;

struct ObservationState {
    current: Mutex<ControllerObservation>,
    _reservation: MemoryReservation,
    _emergency_memory: MemoryReservation,
    emergency_busy: Mutex<bool>,
    emergency_wake: Condvar,
}
#[derive(Clone)]
pub(crate) struct MaintenanceObserver {
    state: Arc<ObservationState>,
}

pub(super) struct EmergencyProjection {
    state: Arc<ObservationState>,
}
