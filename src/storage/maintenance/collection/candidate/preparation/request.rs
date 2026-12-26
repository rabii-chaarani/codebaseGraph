use super::super::{CleanupMemory, MaintenanceTarget, PreparedTargetBinding};

#[derive(Clone, Copy)]
pub(super) struct Request<'a> {
    pub(super) target: &'a MaintenanceTarget,
    pub(super) binding: &'a PreparedTargetBinding,
    pub(super) memory: &'a CleanupMemory,
    pub(super) cancel: &'a dyn Fn() -> bool,
}
