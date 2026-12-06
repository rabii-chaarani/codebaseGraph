use crate::storage::inventory::MaintenanceTarget;
use crate::storage::maintenance_budget::CleanupMemory;
use crate::storage::maintenance_ownership::{ReferenceDomain, ReferenceEpoch};

mod association;
mod prepare;

pub(super) use prepare::job;

/// One off-permit preparation attempt against the caller’s observed epoch.
pub(super) struct Preparation<'a> {
    pub(super) target: &'a MaintenanceTarget,
    pub(super) domain: &'a ReferenceDomain,
    pub(super) expected: &'a ReferenceEpoch,
    pub(super) memory: &'a CleanupMemory,
    pub(super) cancel: &'a dyn Fn() -> bool,
}

impl<'a> Preparation<'a> {
    pub(super) fn new(
        target: &'a MaintenanceTarget,
        domain: &'a ReferenceDomain,
        expected: &'a ReferenceEpoch,
        memory: &'a CleanupMemory,
        cancel: &'a dyn Fn() -> bool,
    ) -> Self {
        Self {
            target,
            domain,
            expected,
            memory,
            cancel,
        }
    }
}
