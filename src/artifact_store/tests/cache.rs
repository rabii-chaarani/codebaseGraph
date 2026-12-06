use super::super::envelope::{ARTIFACT_FORMAT_VERSION, ENVELOPE_FILE_NAME};
use super::super::{
    is_canonical_payload_conflict, ArtifactExpectations, ArtifactStore, ArtifactWriteOutcome,
    TransientPartition,
};
use super::{sample_partition_for_key, sample_request, sample_snapshot, unique_temp_dir};
use crate::error::NativeError;
use std::fs;

#[test]
fn transient_partition_loads_only_actual_created_file_and_preserves_replacement() {
    let root = unique_temp_dir("codebase-graph-transient-partition");
    fs::create_dir_all(&root).unwrap();
    let key = "a".repeat(64);
    let partition = sample_partition_for_key(&key);
    let expected = ArtifactExpectations {
        path: "src/lib.rs",
        content_hash: "content-hash",
        language: "rust",
    };
    let owner = TransientPartition::create(&root, &key, &partition).unwrap();
    let created = owner.path.clone();
    owner.load(&expected).unwrap().validate_raw_rows().unwrap();
    assert!(owner.load(&expected).is_ok());
    drop(owner);
    assert!(!created.exists());
    let owner = TransientPartition::create(&root, &key, &partition).unwrap();
    let replaced = owner.path.clone();
    let retained = root.join("retained-own-copy");
    fs::rename(&replaced, &retained).unwrap();
    fs::write(&replaced, b"foreign replacement must remain").unwrap();
    let id = crate::storage::locks::path_identity(&replaced).unwrap();
    assert!(owner.load(&expected).is_err());
    drop(owner);
    assert_eq!(crate::storage::locks::path_identity(&replaced).unwrap(), id);
    assert_eq!(
        fs::read(&replaced).unwrap(),
        b"foreign replacement must remain"
    );
    assert!(retained.is_file());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn transient_fallback_selects_only_explicit_canonical_payload_conflict() {
    assert!(is_canonical_payload_conflict(&NativeError::InvalidInput(
        "artifact_existing_payload_differs_or_unproven".into(),
    )));
    assert!(!is_canonical_payload_conflict(&NativeError::InvalidInput(
        "artifact_publication_parent_changed".into(),
    )));
    assert!(!is_canonical_payload_conflict(&NativeError::Io(
        std::io::ErrorKind::NotFound.into()
    )));
}

#[test]
fn artifact_store_roundtrips_raw_partition_and_reuses_existing_payload() {
    let root = unique_temp_dir("codebase-graph-artifacts");
    let store = ArtifactStore::new(&root);
    let request = sample_request();
    let snapshot = sample_snapshot();
    let key =
        ArtifactStore::key_for_request(&request, &snapshot, request.profiles.first()).unwrap();
    let partition = sample_partition_for_key(&key);

    let first = store.store_partition(&key, &partition).unwrap();
    let second = store.store_partition(&key, &partition).unwrap();
    let loaded = store
        .load_partition(
            &key,
            &ArtifactExpectations {
                path: "src/lib.rs",
                content_hash: "content-hash",
                language: "rust",
            },
        )
        .unwrap()
        .unwrap();

    assert_eq!(first, ArtifactWriteOutcome::Written);
    assert_eq!(second, ArtifactWriteOutcome::Reused);
    assert_eq!(loaded.entry.artifact_key.as_deref(), Some(key.as_str()));
    loaded.validate_raw_rows().unwrap();

    let _ = fs::remove_dir_all(root);
}

#[test]
fn artifact_store_treats_corrupt_or_mismatched_payloads_as_cache_miss() {
    let root = unique_temp_dir("codebase-graph-artifacts-corrupt");
    let store = ArtifactStore::new(&root);
    let request = sample_request();
    let snapshot = sample_snapshot();
    let key =
        ArtifactStore::key_for_request(&request, &snapshot, request.profiles.first()).unwrap();
    let payload_dir = root.join(&key[..2]).join(&key);
    fs::create_dir_all(&payload_dir).unwrap();
    fs::write(payload_dir.join(ENVELOPE_FILE_NAME), "{not-json").unwrap();

    let loaded = store
        .load_partition(
            &key,
            &ArtifactExpectations {
                path: "src/lib.rs",
                content_hash: "content-hash",
                language: "rust",
            },
        )
        .unwrap();
    assert!(loaded.is_none());

    let _ = fs::remove_dir_all(root);
}

#[test]
fn artifact_store_rejects_prior_format_envelopes() {
    let root = unique_temp_dir("codebase-graph-artifacts-format");
    let store = ArtifactStore::new(&root);
    let request = sample_request();
    let snapshot = sample_snapshot();
    let key =
        ArtifactStore::key_for_request(&request, &snapshot, request.profiles.first()).unwrap();
    let partition = sample_partition_for_key(&key);
    store.store_partition(&key, &partition).unwrap();

    let payload_path = root.join(&key[..2]).join(&key).join(ENVELOPE_FILE_NAME);
    let mut envelope: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&payload_path).unwrap()).unwrap();
    envelope["format_version"] = serde_json::Value::from(ARTIFACT_FORMAT_VERSION - 1);
    fs::write(&payload_path, serde_json::to_vec(&envelope).unwrap()).unwrap();

    let loaded = store
        .load_partition(
            &key,
            &ArtifactExpectations {
                path: "src/lib.rs",
                content_hash: "content-hash",
                language: "rust",
            },
        )
        .unwrap();
    assert!(loaded.is_none());

    let _ = fs::remove_dir_all(root);
}

#[test]
fn artifact_store_rejects_wrong_expected_content() {
    let root = unique_temp_dir("codebase-graph-artifacts-expected");
    let store = ArtifactStore::new(&root);
    let request = sample_request();
    let snapshot = sample_snapshot();
    let key =
        ArtifactStore::key_for_request(&request, &snapshot, request.profiles.first()).unwrap();
    let partition = sample_partition_for_key(&key);
    store.store_partition(&key, &partition).unwrap();

    let loaded = store
        .load_partition(
            &key,
            &ArtifactExpectations {
                path: "src/lib.rs",
                content_hash: "other-hash",
                language: "rust",
            },
        )
        .unwrap();
    assert!(loaded.is_none());

    let _ = fs::remove_dir_all(root);
}

#[test]
fn malformed_artifact_keys_are_treated_as_cache_miss_and_safe_delete_noops() {
    let root = unique_temp_dir("codebase-graph-artifacts-malformed");
    let store = ArtifactStore::new(&root);

    assert!(store
        .load_partition(
            "no",
            &ArtifactExpectations {
                path: "src/lib.rs",
                content_hash: "content-hash",
                language: "rust",
            }
        )
        .unwrap()
        .is_none());
    assert!(!store.delete_key("not-hex").unwrap());

    let _ = fs::remove_dir_all(root);
}

#[test]
fn artifact_store_commits_only_durable_artifact_directories() {
    let root = unique_temp_dir("codebase-graph-artifacts-durable");
    let store = ArtifactStore::new(&root);
    let request = sample_request();
    let snapshot = sample_snapshot();
    let key =
        ArtifactStore::key_for_request(&request, &snapshot, request.profiles.first()).unwrap();

    let partition = sample_partition_for_key(&key);
    store.store_partition(&key, &partition).unwrap();

    let keys = store.list_keys().unwrap();
    assert_eq!(keys, vec![key.clone()]);
    assert!(root
        .join(&key[..2])
        .join(&key)
        .join(ENVELOPE_FILE_NAME)
        .exists());
    assert_eq!(
        fs::read_dir(&root)
            .unwrap()
            .filter_map(Result::ok)
            .filter(|entry| entry.file_name().to_string_lossy().starts_with(".tmp-"))
            .count(),
        0
    );
    assert!(store
        .delete_key(&key)
        .unwrap_err()
        .to_string()
        .contains("requires_current_maintenance_authority"));
    assert_eq!(store.list_keys().unwrap(), vec![key.clone()]);

    let _ = fs::remove_dir_all(root);
}

#[test]
fn corrupt_existing_artifact_is_preserved_on_prepublication_failure() {
    let root = unique_temp_dir("codebase-graph-artifacts-replace");
    let store = ArtifactStore::new(&root);
    let request = sample_request();
    let snapshot = sample_snapshot();
    let key =
        ArtifactStore::key_for_request(&request, &snapshot, request.profiles.first()).unwrap();

    assert_eq!(
        store
            .store_partition(&key, &sample_partition_for_key(&key))
            .unwrap(),
        ArtifactWriteOutcome::Written
    );

    let payload_path = root.join(&key[..2]).join(&key).join(ENVELOPE_FILE_NAME);
    let mut corrupted: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&payload_path).unwrap()).unwrap();
    corrupted["partition_payload_sha256"] = serde_json::Value::String("deadbeef".to_string());
    fs::write(
        &payload_path,
        serde_json::to_vec_pretty(&corrupted).unwrap(),
    )
    .unwrap();

    let before = fs::read(&payload_path).unwrap();
    let before_identity = crate::storage::locks::path_identity(&payload_path).unwrap();
    assert!(store
        .store_partition(&key, &sample_partition_for_key(&key))
        .unwrap_err()
        .to_string()
        .contains("differs_or_unproven"));
    assert_eq!(fs::read(&payload_path).unwrap(), before);
    assert_eq!(
        crate::storage::locks::path_identity(&payload_path).unwrap(),
        before_identity
    );
    assert!(store
        .load_partition(
            &key,
            &ArtifactExpectations {
                path: "src/lib.rs",
                content_hash: "content-hash",
                language: "rust"
            }
        )
        .unwrap()
        .is_none());

    let _ = fs::remove_dir_all(root);
}

#[cfg(unix)]
#[test]
fn artifact_cleanup_rejects_symlinked_entries() {
    use std::os::unix::fs::symlink;

    let root = unique_temp_dir("artifact-store-symlink-cleanup");
    let store = ArtifactStore::new(root.join("artifacts"));
    let key = "c".repeat(64);
    let prefix = root.join("artifacts").join("cc");
    let outside = root.join("outside");
    fs::create_dir_all(&prefix).unwrap();
    fs::create_dir_all(&outside).unwrap();
    fs::write(outside.join("keep.txt"), "keep").unwrap();
    symlink(&outside, prefix.join(&key)).unwrap();

    let error = store.delete_key(&key).unwrap_err();
    assert!(error
        .to_string()
        .contains("requires_current_maintenance_authority"));
    assert_eq!(
        fs::read_to_string(outside.join("keep.txt")).unwrap(),
        "keep"
    );
    let _ = fs::remove_dir_all(root);
}

#[test]
fn dc_s3_artifact_producing_guard_covers_write_reuse_replace_and_failure() {
    use crate::storage::layout::{create_fresh_reference_root, managed::ManagedLayout};
    use crate::storage::locks::{open_locked, LockMode};
    use {
        crate::storage::maintenance::lifecycle::ownership::initialize_fresh_reference_domain,
        crate::storage::maintenance::lifecycle::ownership::observe_reference_epoch,
        crate::storage::maintenance::lifecycle::ownership::EpochObservation,
        crate::storage::maintenance::lifecycle::ownership::ReferenceDomain,
    };
    let root = unique_temp_dir("cleanup-s3-real-artifact-epoch");
    fs::create_dir_all(&root).unwrap();
    let layout = ManagedLayout::new(root.join("storage"));
    let fresh = create_fresh_reference_root(layout.storage_root())
        .unwrap()
        .unwrap();
    layout.ensure_roots().unwrap();
    let writer = open_locked(layout.writer_lock_path(), LockMode::Exclusive).unwrap();
    let domain = ReferenceDomain::managed(&layout).unwrap();
    assert!(initialize_fresh_reference_domain(&domain, &fresh, &writer).unwrap());
    let observe = || match observe_reference_epoch(&domain).unwrap() {
        EpochObservation::Verified(epoch) => epoch,
        other => panic!("producer did not release reference activity: {other:?}"),
    };
    let store = ArtifactStore::new(layout.artifacts_root());
    let key = "a".repeat(64);
    let partition = sample_partition_for_key(&key);
    let before = observe();
    assert_eq!(
        store.store_partition(&key, &partition).unwrap(),
        ArtifactWriteOutcome::Written
    );
    let written = observe();
    assert!(written.counter() > before.counter());
    assert_eq!(
        store.store_partition(&key, &partition).unwrap(),
        ArtifactWriteOutcome::Reused
    );
    let reused = observe();
    assert!(reused.counter() > written.counter());
    let payload = layout
        .artifacts_root()
        .join("aa")
        .join(&key)
        .join(ENVELOPE_FILE_NAME);
    fs::write(&payload, b"corrupt old payload").unwrap();
    assert!(store.store_partition(&key, &partition).is_err());
    let rejected = observe();
    assert!(rejected.counter() > reused.counter());
    assert_eq!(fs::read(&payload).unwrap(), b"corrupt old payload");
    assert!(store
        .load_partition(
            &key,
            &ArtifactExpectations {
                path: "src/lib.rs",
                content_hash: "content-hash",
                language: "rust"
            }
        )
        .unwrap()
        .is_none());
    let blocked_key = "b".repeat(64);
    let blocked_prefix = layout.artifacts_root().join("bb");
    fs::write(&blocked_prefix, b"foreign prefix sentinel").unwrap();
    assert!(store
        .store_partition(&blocked_key, &sample_partition_for_key(&blocked_key))
        .is_err());
    let failed = observe();
    assert!(failed.counter() > rejected.counter());
    assert_eq!(
        fs::read(blocked_prefix).unwrap(),
        b"foreign prefix sentinel"
    );
    // Key validation precedes even a creating producer guard.
    let absent = root.join("invalid-key-must-not-create");
    assert!(ArtifactStore::new(&absent)
        .store_partition("invalid", &partition)
        .is_err());
    assert!(!absent.exists());
    assert_eq!(observe(), failed);
    drop(writer);
    fs::remove_dir_all(root).unwrap();
}
