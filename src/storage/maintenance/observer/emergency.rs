use std::sync::Arc;

use super::{EmergencyProjection, MaintenanceObserver};

impl MaintenanceObserver {
    pub(in crate::storage::maintenance) fn reserve_emergency(&self) -> EmergencyProjection {
        // Real coordinator execution is serialized. The parked fallback also
        // serializes internal direct Core clones, keeping its precharged
        // minimal projection reserved through handoff.
        let mut busy = self
            .state
            .emergency_busy
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        while *busy {
            busy = self
                .state
                .emergency_wake
                .wait(busy)
                .unwrap_or_else(|error| error.into_inner());
        }
        *busy = true;
        drop(busy);
        EmergencyProjection {
            state: Arc::clone(&self.state),
        }
    }
}

impl Drop for EmergencyProjection {
    fn drop(&mut self) {
        *self
            .state
            .emergency_busy
            .lock()
            .unwrap_or_else(|error| error.into_inner()) = false;
        self.state.emergency_wake.notify_all();
    }
}
