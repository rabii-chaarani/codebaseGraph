use super::*;
impl Drop for MaintenanceExecutionPermit {
    fn drop(&mut self) {
        self.dispatcher.finish_one(self.started);
    }
}

// Driver-only boundary: advisory work never owns this permit. Production
// collection wiring remains gated on the accepted storage controller contract.
impl crate::storage::maintenance::collection::scheduler::MaintenanceAdmission
    for Arc<ExecutionDispatcher>
{
    type Permit = MaintenanceExecutionPermit;

    fn try_acquire(&self) -> Option<Self::Permit> {
        self.try_acquire_maintenance()
    }

    fn stop_admission(&self) {
        ExecutionDispatcher::stop_admission(self);
    }

    #[cfg(test)]
    fn run_recovery(
        &self,
        operation: &mut dyn FnMut() -> Result<
            (),
            crate::storage::maintenance::collection::scheduler::DriverError,
        >,
    ) -> Result<bool, crate::storage::maintenance::collection::scheduler::DriverError> {
        let Some(_permit) = self.try_acquire_maintenance() else {
            return Ok(false);
        };
        operation()?;
        Ok(true)
    }
}

impl ExecutionDispatcher {
    pub(in crate::coordinator) fn try_acquire_maintenance(
        self: &Arc<Self>,
    ) -> Option<MaintenanceExecutionPermit> {
        let _reservation = self.try_reserve()?;
        Some(MaintenanceExecutionPermit {
            dispatcher: Arc::clone(self),
            started: None,
        })
    }
}
