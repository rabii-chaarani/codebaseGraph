use super::*;
#[test]
fn retained_source_observer_keeps_snapshot_image_out_of_fixed_owner_layout() {
    // Measured fixed owner is224B locally; keep its actual source facts in
    // charged storage without imposing relative sizes on other protocols.
    assert!(std::mem::size_of::<PreparedSourceObservation>() <= 512);
    let _: fn(PreparedSourceObservation) = |observation| {
        let _: crate::storage::maintenance::collection::budget::MemoryBox<
            crate::storage::maintenance::legacy::guard::Observation,
        > = observation.observed;
    };
}
