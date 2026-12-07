#[test]
fn private_metadata_owner_keeps_preparation_images_in_charged_boxes() {
    // The former inline scratch/epoch/config owner exceeded this fixed
    // boundary; the shipping boxed factory must keep its result compact.
    assert!(std::mem::size_of::<super::PreparedPrivateMetadata>() <= 2048);
    let _boxed_fields = |value: &super::PreparedPrivateMetadata| {
        let _: &super::MemoryBox<super::FixedControlScratch> = &value.scratch;
        let _: &super::MemoryBox<super::PreparedEpoch> = &value._retained._epoch;
        let _: &super::MemoryBox<super::BoundConfiguration> = &value._retained._binding;
    };
}
use super::*;
use std::fs;
use {
    crate::storage::layout::create_fresh_reference_root,
    crate::storage::layout::generation::managed_generation_id,
};
use {crate::storage::locks::open_locked, crate::storage::locks::try_open_existing_locked};
use {
    crate::storage::maintenance::lifecycle::ownership::initialize_fresh_reference_domain,
    crate::storage::maintenance::lifecycle::ownership::observe_reference_epoch,
    crate::storage::maintenance::lifecycle::ownership::EpochObservation,
    crate::storage::maintenance::lifecycle::ownership::ReferenceMutation,
};
pub(crate) struct Fixture {
    root: PathBuf,
    pub(crate) target: MaintenanceTarget,
    pub(crate) layout: ManagedLayout,
    pub(crate) domain: ReferenceDomain,
    pub(crate) memory: CleanupMemory,
}
impl Fixture {
    pub(crate) fn new() -> Self {
        let root = std::env::temp_dir().join(format!("admit-{}", managed_generation_id()));
        fs::create_dir(&root).unwrap();
        let root = fs::canonicalize(root).unwrap();
        let state = root.join(".codebaseGraph");
        fs::create_dir(&state).unwrap();
        fs::write(state.join("config.json"), br#"{"schema_version":3}"#).unwrap();
        let layout = ManagedLayout::new(state.join("storage"));
        let fresh = create_fresh_reference_root(layout.storage_root())
            .unwrap()
            .unwrap();
        layout.ensure_roots().unwrap();
        fs::create_dir(layout.storage_root().join("workers")).unwrap();
        fs::create_dir(layout.phase_workspace_root()).unwrap();
        for path in [
            layout.writer_lock_path(),
            layout.worker_lock_path(),
            layout.state_lock_path(),
        ] {
            drop(open_locked(path, LockMode::Exclusive).unwrap());
        }
        let writer = open_locked(layout.writer_lock_path(), LockMode::Exclusive).unwrap();
        let domain = ReferenceDomain::managed(&layout).unwrap();
        assert!(initialize_fresh_reference_domain(&domain, &fresh, &writer).unwrap());
        drop(writer);
        Self {
            target: MaintenanceTarget {
                repository_root: root.clone(),
                state_root: state,
                storage_root: None,
                direct_pair: None,
                config_path: None,
            },
            root,
            layout,
            domain,
            memory: CleanupMemory::new(8 * 1024 * 1024).unwrap(),
        }
    }
    pub(crate) fn epoch(&self) -> ReferenceEpoch {
        match observe_reference_epoch(&self.domain).unwrap() {
            EpochObservation::Verified(epoch) => epoch,
            other => panic!("{other:?}"),
        }
    }
    pub(crate) fn prepared(&self) -> PreparedCanonical {
        prepare_canonical(&self.target, &self.domain, &self.epoch(), &self.memory).unwrap()
    }
    pub(crate) fn unlocked(&self) {
        for path in [
            self.layout.writer_lock_path(),
            self.layout.worker_lock_path(),
            self.layout.state_lock_path(),
        ] {
            assert!(try_open_existing_locked(&path, LockMode::Exclusive)
                .unwrap()
                .is_some());
        }
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

#[test]
fn simultaneous_preparations_fit_one_account_without_maximum_path_overcharges() {
    let f = Fixture::new();
    let before = f.memory.used();
    let witness = prepare_target_binding(&f.target, &f.memory).unwrap();
    let duplicate = witness.duplicate(&f.memory).unwrap();
    let first = f.prepared();
    let second = f.prepared();
    let metadata = prepare_private_metadata(&f.target, &first.origin_scope(), &f.memory).unwrap();
    assert!(f.memory.used() <= f.memory.limit());
    drop((metadata, second, first, duplicate, witness));
    assert_eq!(f.memory.used(), before);
}
#[test]
fn legacy_request_source_replacement_invalidates_confirmation_without_rebinding_runtime() {
    let f = Fixture::new();
    let pair = crate::storage::inventory::default_direct(&f.target);
    fs::write(&pair.database, b"old database").unwrap();
    fs::write(&pair.manifest, b"old manifest").unwrap();
    fs::create_dir(f.target.state_root.join("artifacts")).unwrap();
    let target_before = prepare_target_binding(&f.target, &f.memory)
        .unwrap()
        .digest();
    let requested = prepare_legacy_confirmation_source(&f.target, &f.memory).unwrap();
    assert_eq!(
        requested.facts(),
        capture_legacy_confirmation_source(&f.target, &f.memory).unwrap()
    );
    let replacement = f.target.state_root.join("new-graph");
    fs::write(&replacement, b"new database").unwrap();
    fs::rename(replacement, &pair.database).unwrap();
    let mut scratch = FixedControlScratch::new(
        f.memory
            .reserve(FixedControlScratch::required_bytes())
            .unwrap(),
    )
    .unwrap();
    assert!(requested
        .recheck(
            &mut scratch,
            &mut MutationGrant::for_test(100, std::time::Duration::from_secs(2))
        )
        .is_err());
    assert_ne!(
        requested.facts(),
        capture_legacy_confirmation_source(&f.target, &f.memory).unwrap()
    );
    // An explicit Direct rebuild need not change the Managed runtime. The
    // independently queued source witness still rejects the new source.
    assert_eq!(
        target_before,
        prepare_target_binding(&f.target, &f.memory)
            .unwrap()
            .digest()
    );
    assert_ne!(
        crate::storage::locks::file_identity(requested.pins[0].as_ref().unwrap()).unwrap(),
        crate::storage::locks::path_identity(&pair.database).unwrap()
    );
}
#[test]
fn legacy_request_source_missing_cache_is_noncreating_and_cannot_approve_later_birth() {
    let f = Fixture::new();
    let pair = crate::storage::inventory::default_direct(&f.target);
    let cache = f.target.state_root.join("artifacts");
    let requested = prepare_legacy_confirmation_source(&f.target, &f.memory).unwrap();
    assert!(!pair.database.exists());
    assert!(!pair.manifest.exists());
    assert!(!cache.exists());
    assert_eq!(requested.facts().database, None);
    assert_eq!(requested.facts().caches[0], None);
    fs::create_dir(&cache).unwrap();
    let mut scratch = FixedControlScratch::new(
        f.memory
            .reserve(FixedControlScratch::required_bytes())
            .unwrap(),
    )
    .unwrap();
    assert!(requested
        .recheck(
            &mut scratch,
            &mut MutationGrant::for_test(100, std::time::Duration::from_secs(2))
        )
        .is_err());
    assert_ne!(
        requested.facts(),
        capture_legacy_confirmation_source(&f.target, &f.memory).unwrap()
    );
}
#[test]
fn private_metadata_composes_actual_canonical_root_and_selector_without_reacquisition() {
    let f = Fixture::new();
    let mut canonical = f.prepared();
    let origin = canonical.origin_scope();
    let mut metadata = prepare_private_metadata(&f.target, &origin, &f.memory).unwrap();
    let update = prepare_metadata_control(
        &origin,
        metadata.committed().unwrap(),
        b"canonical-composed",
        &f.memory,
    )
    .unwrap();
    let mut called = false;
    with_prepared_canonical(
        &mut canonical,
        &mut MutationGrant::for_test(100, std::time::Duration::from_secs(2)),
        update.effects(),
        &mut |authority, grant| {
            assert_eq!(authority.root_use.mode(), LockMode::Exclusive);
            assert_eq!(authority.selector.mode(), LockMode::Exclusive);
            with_reserved_canonical_private_metadata(
                &mut metadata,
                authority,
                grant,
                update.effects(),
                &mut |mutation, grant| {
                    called = true;
                    mutation.publish_control(&update, grant)
                },
            )
        },
    )
    .unwrap();
    assert!(called);
    f.unlocked();
    let current = prepare_private_metadata(&f.target, &origin, &f.memory).unwrap();
    assert_eq!(current.payload(), Some(&b"canonical-composed"[..]));
}

#[test]
fn canonical_metadata_composition_rejects_another_root_before_callback() {
    let f = Fixture::new();
    let other = Fixture::new();
    let mut canonical = f.prepared();
    let other_origin = other.prepared().origin_scope();
    let mut metadata =
        prepare_private_metadata(&other.target, &other_origin, &other.memory).unwrap();
    let before = metadata.committed();
    let mut called = false;
    let result = with_prepared_canonical(
        &mut canonical,
        &mut MutationGrant::for_test(100, std::time::Duration::from_secs(2)),
        0,
        &mut |authority, grant| {
            with_reserved_canonical_private_metadata(
                &mut metadata,
                authority,
                grant,
                0,
                &mut |_, _| {
                    called = true;
                    Ok(())
                },
            )
        },
    );
    assert!(result.is_err());
    assert!(!called);
    assert_eq!(metadata.committed(), before);
    assert_eq!(other.epoch().counter(), 0);
    f.unlocked();
    other.unlocked();
}

#[test]
fn private_metadata_composes_actual_owned_root_without_reacquisition() {
    let f = Fixture::new();
    let origin = f.prepared().origin_scope();
    let mut prepared = prepare_private_metadata(&f.target, &origin, &f.memory).unwrap();
    let path = prepared.root_use.path.clone();
    let before = prepared.committed().unwrap();
    let update = prepare_metadata_control(&origin, before, b"owned-root", &f.memory).unwrap();
    let shared_file = open_fixed_control(&path, Kind::File, false, &mut prepared.scratch).unwrap();
    let shared = FixedLockedFile::try_lock(shared_file, LockMode::Shared)
        .unwrap()
        .unwrap();
    let mut called = false;
    assert!(with_reserved_private_metadata_owned_root(
        &mut prepared,
        &shared,
        &mut MutationGrant::for_test(100, std::time::Duration::from_secs(2)),
        update.effects(),
        &mut |_, _| {
            called = true;
            Ok(())
        }
    )
    .is_err());
    assert!(!called);
    drop(shared);
    let file = open_fixed_control(&path, Kind::File, false, &mut prepared.scratch).unwrap();
    let exclusive = FixedLockedFile::try_lock(file, LockMode::Exclusive)
        .unwrap()
        .unwrap();
    let mut grant = MutationGrant::for_test(100, std::time::Duration::from_secs(2));
    grant.take_entries(update.effects()).unwrap();
    with_reserved_private_metadata_owned_root(
        &mut prepared,
        &exclusive,
        &mut grant,
        update.effects(),
        &mut |mutation, grant| mutation.publish_control(&update, grant),
    )
    .unwrap();
    // The callback borrows the actual lease; it remains owned afterward.
    assert_eq!(exclusive.mode(), LockMode::Exclusive);
    assert!(try_open_existing_locked(&path, LockMode::Exclusive)
        .unwrap()
        .is_none());
    drop(exclusive);
    let refreshed = prepare_private_metadata(&f.target, &origin, &f.memory).unwrap();
    assert_eq!(refreshed.committed(), Some(update.next()));
    assert_eq!(f.epoch().counter(), 0);
}
#[test]
fn private_metadata_stages_over_one_hundred_frames_without_advancing_source_epoch() {
    let f = Fixture::new();
    let origin = f.prepared().origin_scope();
    let producer = ReferenceMutation::begin_in_domain(&f.domain).unwrap();
    let source_epoch = 1;
    for index in 0u64..101 {
        let mut prepared = prepare_private_metadata(&f.target, &origin, &f.memory).unwrap();
        let before = prepared.committed().unwrap();
        let offset = prepared.stream_len();
        let intent =
            prepare_metadata_control(&origin, before, &index.to_le_bytes(), &f.memory).unwrap();
        let ready =
            prepare_metadata_control(&origin, intent.next(), &index.to_le_bytes(), &f.memory)
                .unwrap();
        with_private_metadata(
            &mut prepared,
            &mut MutationGrant::for_test(100, std::time::Duration::from_secs(2)),
            14,
            &mut |mutation, grant| {
                mutation.publish_control(&intent, grant)?;
                mutation.append_frame(offset, &index.to_le_bytes(), grant)?;
                mutation.publish_control(&ready, grant)
            },
        )
        .unwrap();
    }
    drop(producer);
    assert_eq!(f.epoch().counter(), source_epoch);
    let prepared = prepare_private_metadata(&f.target, &origin, &f.memory).unwrap();
    assert_eq!(prepared.stream_len(), 808);
    assert_eq!(prepared.committed().unwrap().generation, 202);
    assert_eq!(
        std::fs::read(f.layout.artifacts_root().join(".publication.stream"))
            .unwrap()
            .len(),
        808
    );
}
#[test]
fn private_metadata_resumes_each_durable_control_cut_from_same_bound_files() {
    for cut in 1..=3 {
        let f = Fixture::new();
        let origin = f.prepared().origin_scope();
        let mut prepared = prepare_private_metadata(&f.target, &origin, &f.memory).unwrap();
        let update = prepare_metadata_control(
            &origin,
            prepared.committed().unwrap(),
            b"exact intended metadata",
            &f.memory,
        )
        .unwrap();
        METADATA_WRITE_CUT.with(|value| *value.borrow_mut() = Some(cut));
        let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _ = with_private_metadata(
                &mut prepared,
                &mut MutationGrant::start(),
                6,
                &mut |mutation, grant| mutation.publish_control(&update, grant),
            );
        }));
        assert!(outcome.is_err());
        f.unlocked();
        let mut prepared = prepare_private_metadata(&f.target, &origin, &f.memory).unwrap();
        if let Some(resume) = prepare_metadata_recovery(&prepared, &f.memory).unwrap() {
            with_private_metadata(
                &mut prepared,
                &mut MutationGrant::start(),
                resume.effects(),
                &mut |mutation, grant| mutation.publish_control(&resume, grant),
            )
            .unwrap();
        }
        let prepared = prepare_private_metadata(&f.target, &origin, &f.memory).unwrap();
        assert_eq!(prepared.committed(), Some(update.next()));
        assert_eq!(
            prepared.payload(),
            Some(b"exact intended metadata".as_slice())
        );
        assert_eq!(f.epoch().counter(), 0);
    }
}
#[test]
fn private_metadata_partial_frame_and_reset_preserve_unknown_bytes() {
    use std::io::Write;
    let f = Fixture::new();
    let origin = f.prepared().origin_scope();
    let path = f.layout.artifacts_root().join(".publication.stream");
    let frame = [7u8; 512];
    let mut file = std::fs::OpenOptions::new().write(true).open(&path).unwrap();
    file.write_all(&frame[..39]).unwrap();
    file.sync_all().unwrap();
    drop(file);
    let mut prepared = prepare_private_metadata(&f.target, &origin, &f.memory).unwrap();
    with_private_metadata(
        &mut prepared,
        &mut MutationGrant::start(),
        3,
        &mut |mutation, grant| mutation.append_frame(0, &frame, grant),
    )
    .unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), frame);
    let mut prepared = prepare_private_metadata(&f.target, &origin, &f.memory).unwrap();
    let mut file = std::fs::OpenOptions::new()
        .append(true)
        .open(&path)
        .unwrap();
    file.write_all(b"unknown tail").unwrap();
    file.sync_all().unwrap();
    drop(file);
    assert!(with_private_metadata(
        &mut prepared,
        &mut MutationGrant::start(),
        2,
        &mut |mutation, grant| mutation.reset_stream(512, grant)
    )
    .is_err());
    assert_eq!(std::fs::metadata(&path).unwrap().len(), 524);
    // Unknown bytes remain untouched. Only a separate fully verified
    // owned prefix is eligible for S3's durable ResetIntent.
    let clean = Fixture::new();
    let clean_origin = clean.prepared().origin_scope();
    let clean_path = clean.layout.artifacts_root().join(".publication.stream");
    std::fs::write(&clean_path, frame).unwrap();
    let mut clean_prepared =
        prepare_private_metadata(&clean.target, &clean_origin, &clean.memory).unwrap();
    with_private_metadata(
        &mut clean_prepared,
        &mut MutationGrant::start(),
        2,
        &mut |mutation, grant| mutation.reset_stream(512, grant),
    )
    .unwrap();
    assert_eq!(std::fs::metadata(clean_path).unwrap().len(), 0);
    assert_eq!(f.epoch().counter(), 0);
    assert_eq!(std::fs::metadata(path).unwrap().len(), 524);
}
#[test]
fn target_binding_duplicate_retains_actual_legacy_objects_and_same_challenge() {
    let f = Fixture::new();
    let root = f.layout.artifacts_root();
    let coordination = root.join(".use.lock");
    std::fs::write(&coordination, b"").unwrap();
    let mut witness = prepare_target_binding(&f.target, &f.memory).unwrap();
    assert!(witness.is_legacy());
    let mut duplicate = witness.duplicate(&f.memory).unwrap();
    assert_eq!(witness.digest(), duplicate.digest());
    assert!(witness.is_current().unwrap());
    std::fs::write(&coordination, b"different generation").unwrap();
    assert!(witness.is_current().is_err());
    assert!(duplicate.is_current().is_err());
    drop(witness);
    assert!(duplicate.is_current().is_err());
}

#[test]
fn local_epoch_invalidates_current_counter_while_unrelated_shared_producer_stays_live() {
    let f = Fixture::new();
    let before = f.epoch().counter();
    let producer = ReferenceMutation::begin_in_domain(&f.domain).unwrap();
    let mut scratch = FixedControlScratch::new(
        f.memory
            .reserve(FixedControlScratch::required_bytes())
            .unwrap(),
    )
    .unwrap();
    let mut read = f.memory.reserve(2048).unwrap().bytes(2048).unwrap();
    let prepared =
        PreparedEpoch::prepare_local(&f.domain, &f.memory, &mut read, &mut scratch).unwrap();
    let advance = prepared
        .with_local_invalidation(
            &mut read,
            &mut scratch,
            &mut MutationGrant::for_test(100, std::time::Duration::from_secs(10)),
            0,
            &mut |advance, _| {
                assert_eq!(advance.before, before + 1);
                assert_eq!(advance.after, before + 2);
                assert!(matches!(
                    observe_reference_epoch(&f.domain).unwrap(),
                    EpochObservation::Pending(_)
                ));
                assert!(producer
                    .artifact_root_producer_capability()
                    .unwrap()
                    .is_some());
                Ok(())
            },
        )
        .unwrap();
    assert_eq!(advance.after, before + 2);
    drop(producer);
    assert_eq!(f.epoch().counter(), before + 2);
}

#[test]
fn canonical_ready_holds_actual_guards_and_compares_before_own_epoch() {
    let f = Fixture::new();
    let before = f.epoch().counter();
    let mut prepared = f.prepared();
    let mut called = false;
    let result = with_prepared_canonical(
        &mut prepared,
        &mut MutationGrant::start(),
        0,
        &mut |authority, _| {
            called = true;
            assert_eq!(authority.epoch().before, before);
            assert_eq!(authority.epoch().after, before + 1);
            assert_eq!(
                authority.directory().identity(),
                crate::storage::locks::path_identity(&f.layout.artifacts_root()).unwrap()
            );
            assert!(
                try_open_existing_locked(&f.layout.writer_lock_path(), LockMode::Exclusive)
                    .unwrap()
                    .is_none()
            );
            Ok(())
        },
    )
    .unwrap();
    assert!(called);
    assert_eq!(result.after, before + 1);
    f.unlocked();
    assert_eq!(f.epoch().counter(), before + 1);
}
#[test]
fn canonical_stale_epoch_and_changed_config_never_enter_callback() {
    let f = Fixture::new();
    let mut prepared = f.prepared();
    drop(ReferenceMutation::begin_in_domain(&f.domain).unwrap());
    let current = f.epoch().counter();
    assert!(with_prepared_canonical(
        &mut prepared,
        &mut MutationGrant::start(),
        0,
        &mut |_, _| panic!("stale callback")
    )
    .is_err());
    assert_eq!(f.epoch().counter(), current);
    f.unlocked();
    let mut prepared = f.prepared();
    fs::write(
        f.target.state_root.join("config.json"),
        br#"{"schema_version":3,"ignored":true}"#,
    )
    .unwrap();
    assert!(with_prepared_canonical(
        &mut prepared,
        &mut MutationGrant::start(),
        0,
        &mut |_, _| panic!("changed callback")
    )
    .is_err());
    assert_eq!(f.epoch().counter(), current);
    f.unlocked();
}
#[test]
fn canonical_large_registry_is_bounded_nonmutating_and_unknown_siblings_survive() {
    let f = Fixture::new();
    let workers = f.layout.storage_root().join("workers");
    fs::create_dir_all(&workers).unwrap();
    for index in 0..1000 {
        fs::write(workers.join(format!("unknown-{index}")), b"foreign").unwrap();
    }
    let current = f.epoch().counter();
    let mut prepared = f.prepared();
    assert!(with_prepared_canonical(
        &mut prepared,
        &mut MutationGrant::start(),
        0,
        &mut |_, _| panic!("nonempty callback")
    )
    .is_err());
    assert_eq!(f.epoch().counter(), current);
    assert_eq!(fs::read_dir(workers).unwrap().count(), 1000);
    f.unlocked();
}
#[test]
fn canonical_small_grant_and_panic_drop_actual_authority_before_work() {
    let f = Fixture::new();
    let current = f.epoch().counter();
    let mut prepared = f.prepared();
    assert!(with_prepared_canonical(
        &mut prepared,
        &mut MutationGrant::for_test(1, std::time::Duration::from_secs(1)),
        1,
        &mut |_, _| panic!("small callback")
    )
    .is_err());
    assert_eq!(f.epoch().counter(), current);
    f.unlocked();
    let mut prepared = f.prepared();
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _ = with_prepared_canonical(
            &mut prepared,
            &mut MutationGrant::start(),
            0,
            &mut |_, _| panic!("fixture callback unwind"),
        );
    }));
    assert!(outcome.is_err());
    f.unlocked();
    assert_eq!(f.epoch().counter(), current + 1);
    // Bulk prepared work is still owned here, AFTER authority unwound.
    drop(prepared);
}
#[test]
fn canonical_live_producer_is_nonblocking_and_preparation_does_not_spend_grant() {
    let f = Fixture::new();
    let mut prepared = f.prepared();
    let producer = ReferenceMutation::begin_in_domain(&f.domain).unwrap();
    assert!(with_prepared_canonical(
        &mut prepared,
        &mut MutationGrant::for_test(100, std::time::Duration::from_secs(10)),
        0,
        &mut |_, _| panic!("live callback")
    )
    .is_err());
    drop(producer);
    f.unlocked();
    let mut prepared = f.prepared();
    // Outlive the production window, then start a fresh fixture grant.
    std::thread::sleep(std::time::Duration::from_millis(110));
    assert!(with_prepared_canonical(
        &mut prepared,
        &mut MutationGrant::for_test(100, std::time::Duration::from_secs(10)),
        0,
        &mut |_, _| Ok(())
    )
    .is_ok());
}

#[test]
fn canonical_ready_rejects_worker_state_that_appears_after_preparation() {
    let f = Fixture::new();
    let mut prepared = f.prepared();
    let before = f.epoch().counter();
    fs::write(f.layout.worker_state_path(), b"new worker state").unwrap();
    let result = with_prepared_canonical(
        &mut prepared,
        &mut MutationGrant::start(),
        0,
        &mut |_, _| panic!("worker state appeared before effects"),
    );
    assert!(result.is_err());
    assert_eq!(f.epoch().counter(), before);
    f.unlocked();
}

#[test]
fn legacy_confirmation_checkpoint_rejects_unflagged_cache_identity() {
    use sha2::{Digest, Sha256};
    let f = Fixture::new();
    let facts = capture_legacy_confirmation_source(&f.target, &f.memory).unwrap();
    assert!(facts.caches[0].is_none());
    let mut encoded = [0; 512];
    facts.encode_checkpoint(&mut encoded);
    assert_eq!(
        LegacyConfirmationSource::decode_checkpoint(&encoded).unwrap(),
        facts
    );
    encoded[176] = 17;
    let digest = Sha256::digest(&encoded[..480]);
    encoded[480..].copy_from_slice(&digest);
    assert!(matches!(
        LegacyConfirmationSource::decode_checkpoint(&encoded),
        Err(AdmissionError::Invalid(Problem::InvalidRecord))
    ));
}

#[test]
fn private_metadata_does_not_overwrite_a_different_partial_prefix() {
    let f = Fixture::new();
    let path = f.layout.artifacts_root().join(".publication.stream");
    let original = [8; 39];
    fs::write(&path, original).unwrap();
    let origin = f.prepared().origin_scope();
    let mut prepared = prepare_private_metadata(&f.target, &origin, &f.memory).unwrap();
    let result = with_private_metadata(
        &mut prepared,
        &mut MutationGrant::start(),
        3,
        &mut |mutation, grant| mutation.append_frame(0, &[7; 512], grant),
    );
    assert!(matches!(
        result,
        Err(AdmissionError::Invalid(Problem::Changed))
    ));
    assert_eq!(fs::read(path).unwrap(), original);
}
