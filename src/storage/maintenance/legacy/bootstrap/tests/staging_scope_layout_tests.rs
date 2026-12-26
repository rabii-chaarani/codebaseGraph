use super::*;
#[test]
fn prepared_staging_scope_keeps_binding_and_scratch_images_boxed() {
    assert!(std::mem::size_of::<PreparedLegacyStagingScope>() <= 2048);
    let _: fn(PreparedLegacyStagingScope) = |scope| {
        let _: crate::storage::maintenance::collection::budget::MemoryBox<PreparedTargetBinding> =
            scope.binding;
        let _: crate::storage::maintenance::collection::budget::MemoryBox<FixedControlScratch> =
            scope.scratch;
    };
}
