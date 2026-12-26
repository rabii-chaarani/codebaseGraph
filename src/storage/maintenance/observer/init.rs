use std::alloc::Layout;
use std::sync::{Arc, Condvar, Mutex};

use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::ResourceLimit,
};

use super::{ControllerObservation, MaintenanceObserver, ObservationState, PROJECTION_BYTES};

impl MaintenanceObserver {
    pub(crate) fn new(memory: &CleanupMemory) -> Result<Self, ResourceLimit> {
        let layout = Layout::new::<[usize; 2]>()
            .extend(Layout::new::<ObservationState>())
            .map_err(|_| ResourceLimit::ArithmeticOverflow)?
            .0
            .pad_to_align();
        let reservation = memory.reserve(layout.size())?;
        let emergency_memory = memory.reserve(PROJECTION_BYTES)?;
        Ok(Self {
            state: Arc::new(ObservationState {
                current: Mutex::new(ControllerObservation::default()),
                _reservation: reservation,
                _emergency_memory: emergency_memory,
                emergency_busy: Mutex::new(false),
                emergency_wake: Condvar::new(),
            }),
        })
    }
}
