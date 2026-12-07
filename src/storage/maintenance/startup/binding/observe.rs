use crate::storage::maintenance::collection::budget::CleanupMemory;
use crate::storage::maintenance::collection::scheduler::TargetBinding;
use crate::storage::maintenance::lifecycle::admission::observe_maintenance_binding;

use super::super::super::confirmation_source::prepare_confirmation_source;
use super::super::AccountedMaintenanceTarget;
use super::StartupBinding;

impl StartupBinding {
    pub(in crate::storage::maintenance::startup) fn observe(
        target: &AccountedMaintenanceTarget,
        memory: &CleanupMemory,
        confirmation: bool,
    ) -> Self {
        let binding = observe_maintenance_binding(target.target(), memory).ok();
        let source = if confirmation && target.accepts_legacy_confirmation() && binding.is_some() {
            prepare_confirmation_source(target.target(), memory)
        } else {
            None
        };
        Self {
            binding: TargetBinding(binding.unwrap_or([0; 32])),
            source,
        }
    }
}
