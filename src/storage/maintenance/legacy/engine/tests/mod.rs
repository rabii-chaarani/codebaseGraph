use super::*;
use crate::storage::layout::generation::managed_generation_id;
use crate::storage::maintenance::lifecycle::admission::tests::Fixture;
use std::fs;

#[test]
fn legacy_bootstrap_active_pointer_requires_producer_schema() {
    let fixture = Fixture::new();
    let generation_id = managed_generation_id();
    let pointer = fixture.layout.active_pointer_path();
    let wire = |version| {
        serde_json::to_vec(&serde_json::json!({
            "schema_version": version,
            "generation_id": generation_id,
        }))
        .unwrap()
    };
    fs::write(&pointer, wire(2)).unwrap();
    let (_, generation) = active_generation(&fixture.target, &fixture.memory)
        .unwrap()
        .unwrap();
    assert_eq!(
        generation,
        fixture.layout.generation(&generation_id).unwrap().root()
    );
    fs::write(pointer, wire(1)).unwrap();
    assert!(matches!(
        active_generation(&fixture.target, &fixture.memory),
        Err(FixedControlError::Invalid(
            FixedControlProblem::InvalidRecord
        ))
    ));
}
