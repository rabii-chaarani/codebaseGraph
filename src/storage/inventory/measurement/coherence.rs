//! The byte walk is an advisory snapshot. Compare both configuration and
//! reference-epoch witnesses around it to detect a concurrent publication or
//! a change in the selected storage. Observe the binding after the epoch on
//! exit, reversing the order used on entry.

use crate::storage::inventory::MaintenanceTarget;
use crate::storage::maintenance::collection::budget::CleanupMemory;
use crate::storage::maintenance::lifecycle::admission::observe_maintenance_binding;
use {
    crate::storage::maintenance::lifecycle::ownership::ReferenceDomain,
    crate::storage::maintenance::lifecycle::ownership::ReferenceEpoch,
};

mod reference;

pub(super) struct Coherence {
    domain: Option<ReferenceDomain>,
    binding: Option<[u8; 32]>,
    epoch: Option<ReferenceEpoch>,
}

impl Coherence {
    pub(super) fn start(target: &MaintenanceTarget, memory: &CleanupMemory) -> Self {
        let domain = reference::domain(target);
        // Configuration supplies the selected destination. Take its first
        // witness before observing the epoch in that destination.
        let binding = observe_maintenance_binding(target, memory).ok();
        let epoch = reference::verified(domain.as_ref());
        Self {
            domain,
            binding,
            epoch,
        }
    }

    pub(super) fn is_current(&self, target: &MaintenanceTarget, memory: &CleanupMemory) -> bool {
        // Verify against the captured domain, including its original
        // destination identities, before re-reading the configuration.
        let epoch = reference::verified(self.domain.as_ref());
        let binding = observe_maintenance_binding(target, memory).ok();
        self.epoch.is_some()
            && self.epoch == epoch
            && self.binding.is_some()
            && self.binding == binding
    }
}
