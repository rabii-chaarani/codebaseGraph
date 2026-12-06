use super::*;
#[test]
fn prepared_source_observation_keeps_snapshot_and_recovery_images_boxed() {
    // Measured fixed owner is48B on the qualified local compiler/target;
    // larger protocol images must not be copied above hot snapshot reads.
    assert!(std::mem::size_of::<PreparedSourceObservationData>() <= 128);
    let _: fn(PreparedSourceObservationData) = |data| {
        let _: crate::storage::maintenance::collection::budget::MemoryBox<Observation> =
            data.observed;
        let _: Option<
            crate::storage::maintenance::collection::budget::MemoryBox<PreparedSourceRecovery>,
        > = data.recovery;
    };
}
