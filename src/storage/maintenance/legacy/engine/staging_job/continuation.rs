mod owner;
mod resume;
mod stream_slot;

use super::super::{dispatch::Request, CleanupMemory, MaintenanceTarget};

pub(in crate::storage::maintenance::legacy::engine::staging_job) struct Continuation<'a> {
    pub(in crate::storage::maintenance::legacy::engine::staging_job) target: &'a MaintenanceTarget,
    pub(in crate::storage::maintenance::legacy::engine::staging_job) memory: &'a CleanupMemory,
    pub(in crate::storage::maintenance::legacy::engine::staging_job) cancel: &'a dyn Fn() -> bool,
}

impl<'a> Continuation<'a> {
    pub(super) fn from_request(request: &Request<'a>) -> Self {
        Self {
            target: request.target,
            memory: request.memory,
            cancel: request.cancel,
        }
    }
}
