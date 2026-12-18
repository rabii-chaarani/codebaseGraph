use super::super::envelope::ENVELOPE_FILE_NAME;
use super::super::keys::decode_key;
use super::super::publication::PRODUCER_HOOK;
use super::super::{ArtifactExpectations, ArtifactStore, ArtifactWriteOutcome};
use super::{sample_partition_for_key, unique_temp_dir};
use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::io::Write;
use std::path::PathBuf;

fn tracked_origin_fixture(label: &str) -> (PathBuf, PathBuf) {
    use {
        crate::storage::layout::create_fresh_reference_root,
        crate::storage::layout::managed::ManagedLayout, crate::storage::locks::open_locked,
        crate::storage::locks::LockMode,
        crate::storage::maintenance::lifecycle::ownership::initialize_fresh_reference_domain,
        crate::storage::maintenance::lifecycle::ownership::ReferenceDomain,
    };
    let base = unique_temp_dir(label);
    fs::create_dir_all(&base).unwrap();
    // Darwin's temp_dir may spell /var through a symlink. Positive
    // capability fixtures use the actual created root, as production gates
    // intentionally reject unresolved alias components.
    let base = fs::canonicalize(base).unwrap();
    let layout = ManagedLayout::new(base.join("storage"));
    let fresh = create_fresh_reference_root(layout.storage_root())
        .unwrap()
        .unwrap();
    layout.ensure_roots().unwrap();
    let writer = open_locked(layout.writer_lock_path(), LockMode::Exclusive).unwrap();
    let domain = ReferenceDomain::managed(&layout).unwrap();
    assert!(initialize_fresh_reference_domain(&domain, &fresh, &writer).unwrap());
    drop(writer);
    (base, layout.artifacts_root().to_path_buf())
}
fn observed_origin(
    root: &std::path::Path,
    key: &str,
) -> crate::storage::maintenance::lifecycle::origin::OriginObservation {
    use {
        crate::storage::locks::path_identity, crate::storage::locks::RootedDirectory,
        crate::storage::maintenance::collection::budget::CleanupMemory,
        crate::storage::maintenance::lifecycle::origin::observe_artifact_origin,
    };
    let root = RootedDirectory::open_readonly_root(root, path_identity(root).unwrap()).unwrap();
    let directory = root
        .open_directory_readonly(&key.as_bytes()[..2])
        .unwrap()
        .open_directory_readonly(key.as_bytes())
        .unwrap();
    let payload = directory
        .open_readonly_file(ENVELOPE_FILE_NAME.as_bytes())
        .unwrap();
    let memory = CleanupMemory::new(128 * 1024).unwrap();
    let floor = memory.used();
    let result =
        observe_artifact_origin(&root, &directory, &payload, decode_key(key), &memory).unwrap();
    assert_eq!(memory.used(), floor);
    result
}
#[test]
fn dc_origin_parallel_parser_publications_both_retain_real_creation_receipts() {
    use {
        crate::storage::maintenance::lifecycle::origin::OriginObservation,
        crate::storage::maintenance::lifecycle::origin::OriginPhase,
    };
    let (base, root) = tracked_origin_fixture("dc-origin-parallel");
    let store = ArtifactStore::new(&root);
    let barrier = std::sync::Arc::new(std::sync::Barrier::new(2));
    let mut workers = Vec::new();
    for key in ["a".repeat(64), "b".repeat(64)] {
        let store = store.clone();
        let barrier = barrier.clone();
        workers.push(std::thread::spawn(move || {
            let partition = sample_partition_for_key(&key);
            barrier.wait();
            assert_eq!(
                store.store_partition(&key, &partition).unwrap(),
                ArtifactWriteOutcome::Written
            );
            key
        }));
    }
    for worker in workers {
        let key = worker.join().unwrap();
        assert!(
            matches!(observed_origin(&root,&key),OriginObservation::Observed(facts) if facts.phase==OriginPhase::Published && facts.directory_created && facts.payload_created)
        );
    }
    fs::remove_dir_all(base).unwrap();
}
#[test]
fn dc_origin_actual_fresh_publication_reuse_bounded_receipt_and_old_load_no_attestation() {
    use {
        crate::storage::maintenance::lifecycle::origin::OriginObservation,
        crate::storage::maintenance::lifecycle::origin::OriginPhase,
    };
    let (base, root) = tracked_origin_fixture("dc-origin-real-fresh");
    let store = ArtifactStore::new(&root);
    let key = "e".repeat(64);
    let partition = sample_partition_for_key(&key);
    assert_eq!(
        store.store_partition(&key, &partition).unwrap(),
        ArtifactWriteOutcome::Written
    );
    let OriginObservation::Observed(facts) = observed_origin(&root, &key) else {
        panic!("fresh real producer must attest")
    };
    assert_eq!(facts.phase, OriginPhase::Published);
    assert!(facts.directory_created && facts.payload_created);
    assert!(!facts.torn_tail);
    let dir = root.join("ee").join(&key);
    let receipt = dir.join(".entry-origin");
    let bytes = fs::read(&receipt).unwrap();
    assert_eq!(bytes.len(), 2048);
    let identity = crate::storage::locks::path_identity(&receipt).unwrap();
    for _ in 0..3 {
        assert_eq!(
            store.store_partition(&key, &partition).unwrap(),
            ArtifactWriteOutcome::Reused
        );
        assert_eq!(fs::read(&receipt).unwrap(), bytes);
        assert_eq!(
            crate::storage::locks::path_identity(&receipt).unwrap(),
            identity
        );
    }
    fs::remove_file(&receipt).unwrap();
    fs::write(dir.join("foreign-neighbor"), b"keep").unwrap();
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
        .is_some());
    assert!(!receipt.exists());
    assert_eq!(
        store.store_partition(&key, &partition).unwrap(),
        ArtifactWriteOutcome::Reused
    );
    let OriginObservation::Observed(reused) = observed_origin(&root, &key) else {
        panic!("fresh exact equal reuse must attest leaf")
    };
    assert_eq!(reused.phase, OriginPhase::Published);
    assert!(!reused.directory_created && !reused.payload_created);
    assert_eq!(reused.payload, facts.payload);
    assert_eq!(fs::read(dir.join("foreign-neighbor")).unwrap(), b"keep");
    fs::remove_dir_all(base).unwrap();
}
#[test]
fn dc_origin_missing_payload_is_republished_without_adopting_retained_directory() {
    use crate::storage::maintenance::lifecycle::origin::OriginObservation;
    let (base, root) = tracked_origin_fixture("dc-origin-republish-missing");
    let store = ArtifactStore::new(&root);
    let key = "b".repeat(64);
    let partition = sample_partition_for_key(&key);
    assert_eq!(
        store.store_partition(&key, &partition).unwrap(),
        ArtifactWriteOutcome::Written
    );
    let dir = root.join("bb").join(&key);
    let receipt = dir.join(".entry-origin");
    let payload = dir.join("partition.json");
    let directory_id = crate::storage::locks::path_identity(&dir).unwrap();
    let receipt_id = crate::storage::locks::path_identity(&receipt).unwrap();
    let receipt_bytes = fs::read(&receipt).unwrap();
    let OriginObservation::Observed(facts) = observed_origin(&root, &key) else {
        panic!("actual producer must establish the original receipt");
    };
    assert_eq!(
        crate::storage::locks::created_file_nonce(&File::open(&receipt).unwrap()).unwrap(),
        Some(facts.operation_nonce)
    );

    // Keep the removed inode open so the fresh producer cannot receive its
    // identity through immediate filesystem inode reuse.
    let old_payload = File::open(&payload).unwrap();
    let old_payload_id = crate::storage::locks::file_identity(&old_payload).unwrap();
    fs::remove_file(&payload).unwrap();
    let neighbor = dir.join("foreign-neighbor");
    fs::write(&neighbor, b"keep at original path").unwrap();
    let neighbor_id = crate::storage::locks::path_identity(&neighbor).unwrap();
    assert_eq!(
        store.store_partition(&key, &partition).unwrap(),
        ArtifactWriteOutcome::Written
    );
    assert_eq!(
        crate::storage::locks::path_identity(&dir).unwrap(),
        directory_id
    );
    assert_eq!(
        crate::storage::locks::path_identity(&receipt).unwrap(),
        receipt_id
    );
    assert_eq!(fs::read(&receipt).unwrap(), receipt_bytes);
    assert_eq!(
        crate::storage::locks::path_identity(&neighbor).unwrap(),
        neighbor_id
    );
    assert_eq!(fs::read(&neighbor).unwrap(), b"keep at original path");
    assert_ne!(
        crate::storage::locks::path_identity(&payload).unwrap(),
        old_payload_id
    );
    assert!(matches!(
        observed_origin(&root, &key),
        OriginObservation::Unknown(_)
    ));
    assert!(store
        .load_partition(
            &key,
            &ArtifactExpectations {
                path: "src/lib.rs",
                content_hash: "content-hash",
                language: "rust",
            }
        )
        .unwrap()
        .is_some());
    drop(old_payload);
    fs::remove_dir_all(base).unwrap();
}

#[test]
fn dc_origin_missing_payload_refuses_unstamped_or_spoofed_receipt_birth() {
    use crate::storage::locks::{file_identity, FileIdentity};
    let (base, root) = tracked_origin_fixture("dc-origin-republish-spoof");
    let store = ArtifactStore::new(&root);
    let seed = "a".repeat(64);
    store
        .store_partition(&seed, &sample_partition_for_key(&seed))
        .unwrap();
    let seed_receipt = root.join("aa").join(&seed).join(".entry-origin");
    let original = fs::read(&seed_receipt).unwrap();
    for forged_marker in [false, true] {
        let key = if forged_marker {
            "c".repeat(64)
        } else {
            "b".repeat(64)
        };
        let dir = root.join(&key[..2]).join(&key);
        fs::create_dir_all(&dir).unwrap();
        let directory_id = crate::storage::locks::path_identity(&dir).unwrap();
        let receipt_path = dir.join(".entry-origin");
        let mut receipt = File::create(&receipt_path).unwrap();
        let receipt_id = file_identity(&receipt).unwrap();
        let mut spoofed = original.clone();
        let put_identity = |out: &mut [u8], id: FileIdentity| {
            let (volume, index) = id.fixed_words();
            out[..8].copy_from_slice(&volume.to_le_bytes());
            out[8..16].copy_from_slice(&index.to_le_bytes());
        };
        for image in spoofed.as_chunks_mut::<512>().0.iter_mut() {
            image[64..96].copy_from_slice(&decode_key(&key));
            put_identity(&mut image[208..224], directory_id);
            put_identity(&mut image[240..256], receipt_id);
            let checksum = Sha256::digest(&image[..480]);
            image[480..].copy_from_slice(&checksum);
        }
        receipt.write_all(&spoofed).unwrap();
        if forged_marker {
            // A marker exists, but the actual creator nonce does not match
            // the operation copied into this otherwise rebound chain.
            let mut forged = [0u8; 32];
            getrandom::fill(&mut forged).unwrap();
            crate::storage::locks::set_created_file_nonce(&receipt, &forged).unwrap();
        }
        let neighbor = dir.join("foreign-neighbor");
        fs::write(&neighbor, b"keep").unwrap();
        let neighbor_id = crate::storage::locks::path_identity(&neighbor).unwrap();
        assert!(store
            .store_partition(&key, &sample_partition_for_key(&key))
            .is_err());
        assert!(!dir.join("partition.json").exists());
        assert_eq!(
            crate::storage::locks::path_identity(&dir).unwrap(),
            directory_id
        );
        assert_eq!(
            crate::storage::locks::path_identity(&receipt_path).unwrap(),
            receipt_id
        );
        assert_eq!(fs::read(&receipt_path).unwrap(), spoofed);
        assert_eq!(
            crate::storage::locks::path_identity(&neighbor).unwrap(),
            neighbor_id
        );
        assert_eq!(fs::read(&neighbor).unwrap(), b"keep");
    }
    fs::remove_dir_all(base).unwrap();
}

#[test]
fn dc_origin_unproven_empty_or_different_canonical_is_never_moved_or_overwritten() {
    let (base, root) = tracked_origin_fixture("dc-origin-unproven");
    let store = ArtifactStore::new(&root);
    let seed = "a".repeat(64);
    store
        .store_partition(&seed, &sample_partition_for_key(&seed))
        .unwrap();
    let key = "b".repeat(64);
    let dir = root.join("bb").join(&key);
    fs::create_dir_all(&dir).unwrap();
    let id = crate::storage::locks::path_identity(&dir).unwrap();
    assert!(store
        .store_partition(&key, &sample_partition_for_key(&key))
        .is_err());
    assert_eq!(crate::storage::locks::path_identity(&dir).unwrap(), id);
    assert_eq!(fs::read_dir(&dir).unwrap().count(), 0);
    fs::write(dir.join("partition.json"), b"foreign payload").unwrap();
    fs::write(dir.join("neighbor"), b"foreign sibling").unwrap();
    let payload_id = crate::storage::locks::path_identity(&dir.join("partition.json")).unwrap();
    assert!(store
        .store_partition(&key, &sample_partition_for_key(&key))
        .is_err());
    assert_eq!(
        fs::read(dir.join("partition.json")).unwrap(),
        b"foreign payload"
    );
    assert_eq!(
        crate::storage::locks::path_identity(&dir.join("partition.json")).unwrap(),
        payload_id
    );
    assert_eq!(fs::read(dir.join("neighbor")).unwrap(), b"foreign sibling");
    assert!(!dir.join(".entry-origin").exists());
    fs::remove_dir_all(base).unwrap();
}
#[test]
fn dc_origin_created_temp_foreign_neighbor_stays_at_original_name_on_failure() {
    let (base, root) = tracked_origin_fixture("dc-origin-temp-neighbor");
    let store = ArtifactStore::new(&root);
    let key = "c".repeat(64);
    PRODUCER_HOOK.with(|hook| {
        *hook.borrow_mut() = Some(Box::new(|stage, directory| {
            if stage == "prepared" {
                let mut foreign = directory.create_new(b"foreign-neighbor").unwrap();
                foreign.write_all(b"keep at original address").unwrap();
            }
        }))
    });
    let result = store.store_partition(&key, &sample_partition_for_key(&key));
    PRODUCER_HOOK.with(|hook| hook.borrow_mut().take());
    assert!(result.is_err());
    assert!(!root.join("cc").join(&key).exists());
    let temp = fs::read_dir(&root)
        .unwrap()
        .map(|e| e.unwrap().path())
        .find(|p| {
            p.file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with(".tmp-")
        })
        .unwrap();
    assert_eq!(
        fs::read(temp.join("foreign-neighbor")).unwrap(),
        b"keep at original address"
    );
    assert!(!temp.join("partition.json").exists());
    fs::remove_dir_all(base).unwrap();
}
#[test]
fn dc_origin_optional_busy_publisher_still_writes_rooted_untracked_payload() {
    use crate::storage::locks::open_existing_exclusive;
    use crate::storage::maintenance::lifecycle::origin::OriginObservation;
    let (base, root) = tracked_origin_fixture("dc-origin-optional-publisher");
    let store = ArtifactStore::new(&root);
    let first = "d".repeat(64);
    store
        .store_partition(&first, &sample_partition_for_key(&first))
        .unwrap();
    let selector = open_existing_exclusive(&root.join(".publication.selector")).unwrap();
    let key = "f".repeat(64);
    assert_eq!(
        store
            .store_partition(&key, &sample_partition_for_key(&key))
            .unwrap(),
        ArtifactWriteOutcome::Written
    );
    drop(selector);
    assert_eq!(observed_origin(&root, &key), OriginObservation::Missing);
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
        .is_some());
    assert!(!root.join("ff").join(&key).join(".entry-origin").exists());
    fs::remove_dir_all(base).unwrap();
}
#[test]
fn dc_origin_optional_receipt_completion_failure_preserves_actual_published_payload() {
    let (base, root) = tracked_origin_fixture("dc-origin-postpublish-tracking");
    let store = ArtifactStore::new(&root);
    let key = "a".repeat(64);
    PRODUCER_HOOK.with(|hook| {
        *hook.borrow_mut() = Some(Box::new(|stage, directory| {
            if stage == "published" {
                directory
                    .open_existing(b".entry-origin")
                    .unwrap()
                    .set_len(0)
                    .unwrap();
            }
        }))
    });
    let result = store.store_partition(&key, &sample_partition_for_key(&key));
    PRODUCER_HOOK.with(|hook| hook.borrow_mut().take());
    assert_eq!(result.unwrap(), ArtifactWriteOutcome::Written);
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
        .is_some());
    assert!(matches!(
        observed_origin(&root, &key),
        crate::storage::maintenance::lifecycle::origin::OriginObservation::Unknown(_)
    ));
    fs::remove_dir_all(base).unwrap();
}
#[test]
fn dc_origin_completed_receipt_remains_origin_only_for_nonfinite_loader_failure() {
    let (base, root) = tracked_origin_fixture("dc-origin-nonfinite");
    let store = ArtifactStore::new(&root);
    let key = "9".repeat(64);
    let mut partition = sample_partition_for_key(&key);
    partition.edges[0].confidence = f64::NAN;
    assert_eq!(
        store.store_partition(&key, &partition).unwrap(),
        ArtifactWriteOutcome::Written
    );
    assert!(matches!(
        observed_origin(&root, &key),
        crate::storage::maintenance::lifecycle::origin::OriginObservation::Observed(
            crate::storage::maintenance::lifecycle::origin::OriginFacts {
                phase: crate::storage::maintenance::lifecycle::origin::OriginPhase::Published,
                ..
            }
        )
    ));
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
    fs::remove_dir_all(base).unwrap();
}
