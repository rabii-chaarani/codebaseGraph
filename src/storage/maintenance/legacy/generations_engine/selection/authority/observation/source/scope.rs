use crate::storage::inventory::MaintenanceTarget;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::{CleanupMemory, MemoryBox};
use crate::storage::maintenance::legacy::bootstrap::{
    prepare_legacy_scope, LegacyScope, PreparedLegacyScope,
};
use crate::storage::maintenance::legacy::generations_engine::LegacyNativeScope;
use crate::storage::maintenance::lifecycle::admission::PreparedTargetBinding;

#[inline(never)]
pub(in crate::storage::maintenance::legacy::generations_engine) fn scope_box(
    target: &MaintenanceTarget,
    binding: &PreparedTargetBinding,
    mode: LegacyNativeScope,
    storage: &std::path::Path,
    member: &std::path::Path,
    artifact: &std::path::Path,
    memory: &CleanupMemory,
) -> Result<MemoryBox<PreparedLegacyScope>, FixedControlError> {
    let direct;
    let scope = match mode {
        LegacyNativeScope::ManagedGeneration => LegacyScope::ManagedGeneration {
            storage_root: storage,
            generation_root: member,
        },
        LegacyNativeScope::DefaultDirect => {
            direct = crate::storage::inventory::default_direct(target);
            LegacyScope::DefaultDirect {
                pair: &direct,
                artifact_root: artifact,
            }
        }
    };
    let freeze_cache = mode == LegacyNativeScope::DefaultDirect;
    prepare_legacy_scope(target, binding, scope, freeze_cache, memory)
}
