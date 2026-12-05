use super::super::PreparedLegacyScope;
use super::{captures::Captured, plan::Plan};
use crate::storage::locks::{FixedControlError, COORDINATION_HEADER_BYTES};
use crate::storage::maintenance_admission::PreparedTargetBinding;
use crate::storage::maintenance_budget::{CleanupMemory, MemoryBox};
use crate::storage::maintenance_legacy_guard::LegacyScopeKind;

pub(super) fn boxed(
    binding: &PreparedTargetBinding,
    plan: Plan,
    captured: Captured,
    freeze_cache: bool,
    memory: &CleanupMemory,
) -> Result<MemoryBox<PreparedLegacyScope>, FixedControlError> {
    let freeze_cache = freeze_cache && plan.location.kind == LegacyScopeKind::DefaultDirect;
    MemoryBox::new(
        PreparedLegacyScope {
            enrollment_waiting: false,
            birth: None,
            observation: None,
            coordination: [[0; COORDINATION_HEADER_BYTES]; 3],
            publication: None,
            location: plan.location,
            paths: plan.paths,
            binding: binding.duplicate(memory)?,
            captured,
            freeze_cache,
            confirmation_source: None,
            _floor: plan.floor,
        },
        memory,
    )
    .map_err(FixedControlError::Resource)
}
