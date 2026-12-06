use super::connections::ConnectionPermit;
use crate::api::{ExecutionContext, OperationInvocation};
use std::net::TcpStream;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};

#[derive(Debug)]
pub(super) struct ExecutionJob {
    pub(super) operation_id: String,
    pub(super) invocation: OperationInvocation,
    pub(super) context: ExecutionContext,
    pub(super) legacy_confirmation: Option<bool>,
    pub(super) stream: TcpStream,
    pub(super) _connection: ConnectionPermit,
}

#[derive(Debug, Default)]
pub(super) struct ExecutionDispatchState {
    pub(super) job: Option<ExecutionJob>,
    pub(super) active: bool,
    stopping: bool,
}

#[derive(Debug, Default)]
pub(crate) struct ExecutionDispatcher {
    pub(super) state: Mutex<ExecutionDispatchState>,
    ready: Condvar,
    active_snapshot: AtomicBool,
}

/// Noncloneable ownership of the dispatcher's real execution slot. It has no
/// caller deadline: only completion/drop of the actual maintenance work releases
/// admission, including when its initiating caller has gone away.
#[derive(Debug)]
pub(crate) struct MaintenanceExecutionPermit {
    dispatcher: Arc<ExecutionDispatcher>,
}

impl Drop for MaintenanceExecutionPermit {
    fn drop(&mut self) {
        self.dispatcher.finish_one();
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
    pub(super) fn try_acquire_maintenance(self: &Arc<Self>) -> Option<MaintenanceExecutionPermit> {
        let mut state = self.state.lock().unwrap_or_else(|error| error.into_inner());
        if state.stopping || state.active || state.job.is_some() {
            return None;
        }
        state.active = true;
        self.active_snapshot.store(true, Ordering::Release);
        Some(MaintenanceExecutionPermit {
            dispatcher: Arc::clone(self),
        })
    }

    pub(super) fn try_submit(&self, job: ExecutionJob) -> Result<(), Box<ExecutionJob>> {
        let mut state = self
            .state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if state.stopping || state.active || state.job.is_some() {
            return Err(Box::new(job));
        }
        state.active = true;
        self.active_snapshot.store(true, Ordering::Release);
        state.job = Some(job);
        self.ready.notify_one();
        Ok(())
    }

    pub(super) fn take(&self) -> Option<ExecutionJob> {
        let mut state = self
            .state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        loop {
            if let Some(job) = state.job.take() {
                return Some(job);
            }
            if state.stopping {
                return None;
            }
            state = self
                .ready
                .wait(state)
                .unwrap_or_else(|poisoned| poisoned.into_inner());
        }
    }

    pub(super) fn finish_one(&self) {
        let mut state = self
            .state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        state.active = false;
        self.active_snapshot.store(false, Ordering::Release);
        self.ready.notify_all();
    }

    pub(super) fn stop_admission(&self) {
        let mut state = self
            .state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        state.stopping = true;
        self.ready.notify_all();
    }

    pub(super) fn active(&self) -> bool {
        self.active_snapshot.load(Ordering::Acquire)
    }
}
