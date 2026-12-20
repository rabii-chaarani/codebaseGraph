use crate::storage::{
    inventory::MaintenanceTarget,
    maintenance::{
        collection::budget::CleanupMemory,
        lifecycle::ownership::{ReferenceDomain, ReferenceEpoch},
    },
};

mod exact;

/// Shares the reference epoch and memory account across one candidate preparation pass.
pub(super) struct Planner<'a> {
    pub(super) target: &'a MaintenanceTarget,
    pub(super) domain: &'a ReferenceDomain,
    pub(super) expected: &'a ReferenceEpoch,
    pub(super) memory: &'a CleanupMemory,
    pub(super) cancel: &'a dyn Fn() -> bool,
}
