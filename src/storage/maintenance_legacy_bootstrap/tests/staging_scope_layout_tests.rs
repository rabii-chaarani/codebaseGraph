use super::*;
#[test]
fn prepared_staging_scope_keeps_binding_and_scratch_images_boxed() {
    assert!(std::mem::size_of::<PreparedLegacyStagingScope>() <= 2048);
    let _: fn(PreparedLegacyStagingScope) = |scope| {
        let _: super::super::maintenance_budget::MemoryBox<PreparedTargetBinding> = scope.binding;
        let _: super::super::maintenance_budget::MemoryBox<FixedControlScratch> = scope.scratch;
    };
}
