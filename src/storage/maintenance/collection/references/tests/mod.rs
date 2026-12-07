use super::*;
use std::fs::File;
use {
    crate::storage::inventory::MaintenanceTarget,
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::lifecycle::ownership::ReferenceDomain,
    crate::storage::maintenance::lifecycle::ownership::ReferenceEpoch,
};

use crate::protocol::{ManifestEntry, NativeManifest};
use std::collections::BTreeMap;
struct TestRoot(std::path::PathBuf);
impl TestRoot {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "cleanup-refs-{}",
            crate::storage::layout::generation::managed_generation_id()
        ));
        std::fs::create_dir(&path).unwrap();
        Self(std::fs::canonicalize(path).unwrap())
    }
}
impl Drop for TestRoot {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
fn producer(key: Option<String>) -> Vec<u8> {
    serde_json::to_vec(&NativeManifest {
        schema_version: 2,
        ontology: "code".into(),
        parser_version: "native".into(),
        graph_build_digest: None,
        search_backend: None,
        files: BTreeMap::from([(
            "src/a.rs".into(),
            ManifestEntry {
                path: "src/a.rs".into(),
                content_hash: "hash".into(),
                language: "rust".into(),
                partition_id: "part".into(),
                artifact_key: key,
                node_ids: vec![],
                edge_ids: vec![],
                node_types: BTreeMap::new(),
                edge_types: BTreeMap::new(),
                node_count: 0,
                edge_count: 0,
                materialized_at: String::new(),
            },
        )]),
    })
    .unwrap()
}
fn read(
    bytes: &[u8],
    key: [u8; 32],
    limit: usize,
    cancel: &dyn Fn() -> bool,
) -> Result<bool, ReferenceIssue> {
    let temp = TestRoot::new();
    let path = temp.0.join("manifest.json");
    std::fs::write(&path, bytes).unwrap();
    let file = File::open(path).unwrap();
    let memory = CleanupMemory::new(limit).unwrap();
    let before = memory.used();
    let result = manifest(&file, key, &memory, cancel);
    assert_eq!(memory.used(), before);
    assert!(memory.peak() <= limit);
    result
}
#[test]
fn dc_references_actual_current_manifest_exact_key() {
    let bytes = producer(Some("ab".repeat(32)));
    assert_eq!(read(&bytes, [0xab; 32], 128 * 1024, &|| false), Ok(true));
    assert_eq!(read(&bytes, [0xac; 32], 128 * 1024, &|| false), Ok(false));
    assert_eq!(
        read(&producer(None), [0xab; 32], 128 * 1024, &|| false),
        Ok(false)
    );
}
#[test]
fn dc_references_escaped_keys_match_decoded_exact_bytes() {
    let bytes = producer(Some("ab".repeat(32)));
    let text = String::from_utf8(bytes)
        .unwrap()
        .replace("\"artifact_key\"", "\"artifact_\\u006bey\"")
        .replace(&"ab".repeat(32), &"\\u0061b".repeat(32));
    assert_eq!(
        read(text.as_bytes(), [0xab; 32], 128 * 1024, &|| false),
        Ok(true)
    );
}
#[test]
fn dc_references_duplicate_schema_fields_are_unknown() {
    let text = String::from_utf8(producer(Some("ab".repeat(32)))).unwrap();
    let text = text.replace(
        "\"artifact_key\":",
        "\"artifact_key\":null,\"artifact_key\":",
    );
    assert_eq!(
        read(text.as_bytes(), [0xab; 32], 128 * 1024, &|| false),
        Err(ReferenceIssue::Unknown)
    );
}
#[test]
fn dc_references_duplicate_map_keys_fail_closed_after_last_value() {
    let text = String::from_utf8(producer(None)).unwrap();
    let value: serde_json::Value = serde_json::from_str(&text).unwrap();
    let entry = serde_json::to_string(&value["files"]["src/a.rs"]).unwrap();
    let text = format!(
        r#"{{"schema_version":2,"ontology":"code","parser_version":"native","files":{{"src/a.rs":{entry},"src/\u0061.rs":{entry}}}}}"#
    );
    assert_eq!(
        read(text.as_bytes(), [0; 32], 128 * 1024, &|| false),
        Err(ReferenceIssue::Unknown)
    );
}
#[test]
fn dc_references_malformed_tail_and_required_entry_fields_fail_closed() {
    let bytes = producer(Some("ab".repeat(32)));
    let mut malformed = bytes.clone();
    malformed.extend_from_slice(b"false");
    assert_eq!(
        read(&malformed, [0xab; 32], 128 * 1024, &|| false),
        Err(ReferenceIssue::Unknown)
    );
    let text = String::from_utf8(bytes)
        .unwrap()
        .replace("\"language\":\"rust\",", "");
    assert_eq!(
        read(text.as_bytes(), [0xab; 32], 128 * 1024, &|| false),
        Err(ReferenceIssue::Unknown)
    );
}
#[test]
fn dc_references_historical_arrays_and_invalid_map_values_are_unknown() {
    for files in ["[]", "null", "{\"a\":false}"] {
        let text = format!(
            r#"{{"schema_version":2,"ontology":"code","parser_version":"native","files":{files}}}"#
        );
        assert_eq!(
            read(text.as_bytes(), [0; 32], 128 * 1024, &|| false),
            Err(ReferenceIssue::Unknown)
        );
    }
}
#[test]
fn dc_references_large_irrelevant_string_streams_below_cap() {
    let text = String::from_utf8(producer(None)).unwrap().replacen(
        '{',
        &format!("{{\"extension\":\"{}\",", "x".repeat(1024 * 1024)),
        1,
    );
    assert_eq!(
        read(text.as_bytes(), [0; 32], 32 * 1024, &|| false),
        Ok(false)
    );
}
#[test]
fn dc_references_memory_and_cancellation_are_typed() {
    assert!(matches!(
        read(&producer(None), [0; 32], 1024, &|| false),
        Err(ReferenceIssue::ResourceLimit(_))
    ));
    assert_eq!(
        read(&producer(None), [0; 32], 128 * 1024, &|| true),
        Err(ReferenceIssue::Cancelled)
    );
}
#[test]
fn dc_references_short_prefix_and_long_key_never_match() {
    for key in ["ab".repeat(31), "ab".repeat(33)] {
        assert_eq!(
            read(&producer(Some(key)), [0xab; 32], 128 * 1024, &|| false),
            Ok(false)
        );
    }
}
struct ManagedFixture {
    _root: TestRoot,
    target: MaintenanceTarget,
    layout: crate::storage::layout::managed::ManagedLayout,
    domain: ReferenceDomain,
}
impl ManagedFixture {
    fn new() -> Self {
        use crate::storage::maintenance::lifecycle::ownership::initialize_fresh_reference_domain;
        use {crate::storage::locks::open_locked, crate::storage::locks::LockMode};
        let root = TestRoot::new();
        let layout = crate::storage::layout::managed::ManagedLayout::new(root.0.join("storage"));
        let fresh = crate::storage::layout::create_fresh_reference_root(layout.storage_root())
            .unwrap()
            .unwrap();
        layout.ensure_roots().unwrap();
        let writer = open_locked(layout.writer_lock_path(), LockMode::Exclusive).unwrap();
        let domain = ReferenceDomain::managed(&layout).unwrap();
        assert!(initialize_fresh_reference_domain(&domain, &fresh, &writer).unwrap());
        drop(writer);
        let mutation =
            crate::storage::maintenance::lifecycle::ownership::ReferenceMutation::begin_in_domain(
                &domain,
            )
            .unwrap();
        let generation = layout.generations_root().join("gen-current");
        std::fs::create_dir(&generation).unwrap();
        std::fs::write(
            generation.join("manifest.json"),
            producer(Some("ab".repeat(32))),
        )
        .unwrap();
        drop(mutation);
        let target = MaintenanceTarget {
            repository_root: root.0.clone(),
            state_root: root.0.clone(),
            storage_root: Some(layout.storage_root().to_owned()),
            direct_pair: None,
            config_path: None,
        };
        Self {
            _root: root,
            target,
            layout,
            domain,
        }
    }
    fn observe(&self) -> ReferenceEpoch {
        match crate::storage::maintenance::lifecycle::ownership::observe_reference_epoch(
            &self.domain,
        )
        .unwrap()
        {
            crate::storage::maintenance::lifecycle::ownership::EpochObservation::Verified(e) => e,
            other => panic!("{other:?}"),
        }
    }
}
#[test]
fn dc_references_managed_current_and_predecessor_manifests_are_covered() {
    let f = ManagedFixture::new();
    let memory = CleanupMemory::new(256 * 1024).unwrap();
    let e = f.observe();
    assert_eq!(
        prepare_artifact_references(&f.target, &f.domain, &e, [0xab; 32], &memory, &|| false)
            .unwrap(),
        ArtifactReferences {
            referenced: true,
            complete: true
        }
    );
    assert_eq!(
        prepare_artifact_references(&f.target, &f.domain, &e, [0xac; 32], &memory, &|| false)
            .unwrap(),
        ArtifactReferences {
            referenced: false,
            complete: true
        }
    );
    let mutation =
        crate::storage::maintenance::lifecycle::ownership::ReferenceMutation::begin_in_domain(
            &f.domain,
        )
        .unwrap();
    let generation = f.layout.generations_root().join("gen-leased-or-recovery");
    std::fs::create_dir(&generation).unwrap();
    std::fs::write(
        generation.join("manifest.json"),
        producer(Some("ac".repeat(32))),
    )
    .unwrap();
    drop(mutation);
    assert_eq!(
        prepare_artifact_references(&f.target, &f.domain, &e, [0xac; 32], &memory, &|| false),
        Err(ReferenceIssue::Stale)
    );
    let e = f.observe();
    assert_eq!(
        prepare_artifact_references(&f.target, &f.domain, &e, [0xac; 32], &memory, &|| false)
            .unwrap(),
        ArtifactReferences {
            referenced: true,
            complete: true
        }
    );
}
#[test]
fn dc_references_live_producer_and_changed_epoch_never_prove_absence() {
    let f = ManagedFixture::new();
    let memory = CleanupMemory::new(256 * 1024).unwrap();
    let e = f.observe();
    let mutation =
        crate::storage::maintenance::lifecycle::ownership::ReferenceMutation::begin_in_domain(
            &f.domain,
        )
        .unwrap();
    assert!(
        prepare_artifact_references(&f.target, &f.domain, &e, [0xac; 32], &memory, &|| false)
            .is_err()
    );
    drop(mutation);
    assert_eq!(
        prepare_artifact_references(&f.target, &f.domain, &e, [0xac; 32], &memory, &|| false),
        Err(ReferenceIssue::Stale)
    );
}
#[test]
fn dc_references_recovery_runs_and_unknown_generations_remain_incomplete() {
    let f = ManagedFixture::new();
    let memory = CleanupMemory::new(256 * 1024).unwrap();
    let mutation =
        crate::storage::maintenance::lifecycle::ownership::ReferenceMutation::begin_in_domain(
            &f.domain,
        )
        .unwrap();
    std::fs::create_dir(f.layout.runs_root().join("run-recovery")).unwrap();
    drop(mutation);
    let e = f.observe();
    assert!(
        !prepare_artifact_references(&f.target, &f.domain, &e, [0xac; 32], &memory, &|| false)
            .unwrap()
            .complete
    );
    let mutation =
        crate::storage::maintenance::lifecycle::ownership::ReferenceMutation::begin_in_domain(
            &f.domain,
        )
        .unwrap();
    std::fs::remove_dir(f.layout.runs_root().join("run-recovery")).unwrap();
    std::fs::write(f.layout.generations_root().join("foreign"), b"unknown").unwrap();
    drop(mutation);
    let e = f.observe();
    assert!(
        !prepare_artifact_references(&f.target, &f.domain, &e, [0xac; 32], &memory, &|| false)
            .unwrap()
            .complete
    );
}
#[test]
fn dc_references_source_change_during_scan_cannot_prove_absence() {
    let root = TestRoot::new();
    let path = root.0.join("manifest.json");
    let bytes = producer(None);
    std::fs::write(&path, &bytes).unwrap();
    let file = File::open(&path).unwrap();
    let memory = CleanupMemory::new(128 * 1024).unwrap();
    let calls = std::cell::Cell::new(0);
    let observe = || {
        let n = calls.get() + 1;
        calls.set(n);
        if n == 5 {
            let mut changed = bytes.clone();
            changed.extend_from_slice(b" ");
            std::fs::write(&path, changed).unwrap();
        }
        false
    };
    assert_eq!(
        manifest(&file, [0xab; 32], &memory, &observe),
        Err(ReferenceIssue::Stale)
    );
}
#[test]
fn dc_references_direct_current_and_recovery_manifest_preservation() {
    use crate::storage::inventory::DirectPair;
    use {
        crate::storage::layout::create_fresh_reference_root,
        crate::storage::layout::direct::DirectLayout,
    };
    use {crate::storage::locks::open_locked, crate::storage::locks::LockMode};
    use {
        crate::storage::maintenance::lifecycle::ownership::initialize_fresh_reference_domain,
        crate::storage::maintenance::lifecycle::ownership::observe_reference_epoch,
        crate::storage::maintenance::lifecycle::ownership::ArtifactUseLease,
        crate::storage::maintenance::lifecycle::ownership::EpochObservation,
    };
    let root = TestRoot::new();
    let destination = root.0.join("direct");
    let fresh = create_fresh_reference_root(&destination).unwrap().unwrap();
    let pair = DirectPair {
        database: destination.join("graph.ldb"),
        manifest: destination.join("manifest.json"),
    };
    let layout = DirectLayout::new(&pair.database, &pair.manifest);
    std::fs::write(&pair.database, b"fixture database, never opened").unwrap();
    std::fs::write(&pair.manifest, producer(Some("ab".repeat(32)))).unwrap();
    drop(ArtifactUseLease::acquire_shared(&layout.artifact_root_path()).unwrap());
    let writer = open_locked(layout.writer_lock_path(), LockMode::Exclusive).unwrap();
    let domain = ReferenceDomain::direct(&layout).unwrap();
    assert!(initialize_fresh_reference_domain(&domain, &fresh, &writer).unwrap());
    drop(writer);
    let target = MaintenanceTarget {
        repository_root: root.0.clone(),
        state_root: root.0.clone(),
        storage_root: None,
        direct_pair: Some(pair.clone()),
        config_path: None,
    };
    let memory = CleanupMemory::new(256 * 1024).unwrap();
    let observe = || match observe_reference_epoch(&domain).unwrap() {
        EpochObservation::Verified(e) => e,
        other => panic!("{other:?}"),
    };
    let e = observe();
    assert_eq!(
        prepare_artifact_references(&target, &domain, &e, [0xab; 32], &memory, &|| false).unwrap(),
        ArtifactReferences {
            referenced: true,
            complete: true
        }
    );
    let mutation =
        crate::storage::maintenance::lifecycle::ownership::ReferenceMutation::begin_in_domain(
            &domain,
        )
        .unwrap();
    std::fs::write(
        layout.manifest_candidate_path(),
        producer(Some("ac".repeat(32))),
    )
    .unwrap();
    drop(mutation);
    let e = observe();
    assert!(
        !prepare_artifact_references(&target, &domain, &e, [0xac; 32], &memory, &|| false)
            .unwrap()
            .complete
    );
    let mutation =
        crate::storage::maintenance::lifecycle::ownership::ReferenceMutation::begin_in_domain(
            &domain,
        )
        .unwrap();
    std::fs::remove_file(layout.manifest_candidate_path()).unwrap();
    std::fs::write(layout.journal_path(), b"unknown recovery").unwrap();
    drop(mutation);
    let e = observe();
    assert!(
        !prepare_artifact_references(&target, &domain, &e, [0xac; 32], &memory, &|| false)
            .unwrap()
            .complete
    );
}

fn manifest(
    file: &File,
    key: [u8; 32],
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
) -> Result<bool, ReferenceIssue> {
    Ok(manifest_reference_context(file, key, memory, cancel)?.is_some())
}
