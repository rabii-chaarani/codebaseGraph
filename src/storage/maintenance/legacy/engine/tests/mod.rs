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

#[test]
fn legacy_staging_next_payload_is_strictly_after_acknowledged_name() {
    let fixture = Fixture::new();
    let directory = fixture.target.state_root.join("native-staging");
    fs::create_dir(&directory).unwrap();
    for name in [
        "z_foreign.json",
        "file.json",
        "function.json",
        "repository.json",
    ] {
        fs::write(directory.join(name), b"[]").unwrap();
    }
    let root =
        RootedDirectory::open_readonly_root(&directory, locks::path_identity(&directory).unwrap())
            .unwrap();
    let (chosen, len) = next_staging_payload(&root, None).unwrap();
    assert_eq!(&chosen[..len], b"file.json");
    let (chosen, len) = next_staging_payload(&root, Some(b"file.json")).unwrap();
    assert_eq!(&chosen[..len], b"function.json");
    let (_, len) = next_staging_payload(&root, Some(b"repository.json")).unwrap();
    assert_eq!(len, 0);
}
