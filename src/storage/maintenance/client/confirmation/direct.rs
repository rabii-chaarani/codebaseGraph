use crate::storage::maintenance_scheduler::{DriverLiveness, Trigger};

use super::MaintenanceClient;

impl<A> MaintenanceClient<A> {
    pub(super) fn request_direct_and_wait(&self) -> bool {
        let binding = self.observer.snapshot().binding;
        let snapshot = self.handle.request_and_wait(Trigger::Health, None);
        binding == Some(snapshot.binding)
            && !matches!(
                snapshot.liveness,
                DriverLiveness::Failed | DriverLiveness::Stopped
            )
    }
}
