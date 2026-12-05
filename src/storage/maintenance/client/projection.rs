use super::super::observer::PROJECTION_BYTES;
use super::super::projection::MaintenanceProjection;
use super::MaintenanceClient;

impl<A> MaintenanceClient<A> {
    pub(crate) fn projection(&self) -> MaintenanceProjection {
        match self.memory.reserve(PROJECTION_BYTES) {
            Ok(reservation) => MaintenanceProjection::observed(
                &self.handle.snapshot(),
                &self.observer.snapshot(),
                reservation,
            ),
            Err(_) => {
                let emergency = self.observer.reserve_emergency();
                MaintenanceProjection::limited(self.handle.snapshot().requested, emergency)
            }
        }
    }
}
