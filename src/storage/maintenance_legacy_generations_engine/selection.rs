use super::LegacyNativeScope;
use crate::storage::inventory::MaintenanceTarget;
use crate::storage::maintenance_admission::PreparedTargetBinding;
use crate::storage::maintenance_budget::CleanupMemory;

mod active;
mod authority;
mod discovery;
mod site;

mod parked;

pub(super) use parked::select_or_resume;

pub(super) struct Search<'a> {
    pub(super) target: &'a MaintenanceTarget,
    pub(super) binding: &'a PreparedTargetBinding,
    pub(super) mode: LegacyNativeScope,
    pub(super) memory: &'a CleanupMemory,
    pub(super) cancel: &'a dyn Fn() -> bool,
}
