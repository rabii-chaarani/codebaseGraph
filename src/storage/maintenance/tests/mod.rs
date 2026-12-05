use super::*;
#[test]
fn direct_confirmation_ingress_does_not_pin_legacy_source_or_block_recovery() {
    use super::super::inventory::DirectPair;
    use super::super::layout::direct::DirectLayout;
    use super::super::maintenance_admission::{
        prepare_canonical, prepare_metadata_control, prepare_private_metadata, tests::Fixture,
        with_private_metadata, METADATA_WRITE_CUT,
    };
    use super::super::maintenance_ownership::{self, EpochObservation, ReferenceDomain};
    #[derive(Clone)]
    struct Admission;
    impl MaintenanceAdmission for Admission {
        type Permit = ();
        fn try_acquire(&self) -> Option<()> {
            Some(())
        }
        fn stop_admission(&self) {}
    }
    let mut f = Fixture::new();
    // These real legacy payloads would be pinned by request capture even
    // though the selected destination is an unrelated modern Direct pair.
    let legacy = super::super::inventory::default_direct(&f.target);
    std::fs::write(&legacy.database, b"legacy database").unwrap();
    std::fs::write(&legacy.manifest, b"legacy manifest").unwrap();
    let pair = DirectPair {
        database: f.target.state_root.join("direct").join("graph.ldb"),
        manifest: f.target.state_root.join("direct").join("manifest.json"),
    };
    let layout = DirectLayout::new(&pair.database, &pair.manifest);
    let store = super::super::direct::DirectStore::new(layout.clone()).unwrap();
    drop(store.begin_write().unwrap());
    f.target.direct_pair = Some(pair);
    let domain = ReferenceDomain::direct(&layout).unwrap();
    let EpochObservation::Verified(epoch) =
        maintenance_ownership::observe_reference_epoch(&domain).unwrap()
    else {
        panic!("fresh Direct destination must have a tracked epoch");
    };
    let origin = prepare_canonical(&f.target, &domain, &epoch, &f.memory)
        .unwrap()
        .origin_scope();
    let interrupt = || {
        let mut metadata = prepare_private_metadata(&f.target, &origin, &f.memory).unwrap();
        let mut cursor = MaintenanceCursor::new(origin.incarnation);
        cursor.advance_empty(WorkCategory::Canonical);
        let control = cursor.encode();
        let update =
            prepare_metadata_control(&origin, metadata.committed().unwrap(), &control, &f.memory)
                .unwrap();
        METADATA_WRITE_CUT.with(|value| *value.borrow_mut() = Some(1));
        assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _ = with_private_metadata(
                &mut metadata,
                &mut MutationGrant::for_test(100, std::time::Duration::from_secs(10)),
                update.effects(),
                &mut |mutation, grant| mutation.publish_control(&update, grant),
            );
        }))
        .is_err());
        update.next()
    };
    let initial_commit = interrupt();
    let target = AccountedMaintenanceTarget::copy_from(&f.target, &f.memory).unwrap();
    assert!(!target.accepts_legacy_confirmation());
    let (mut runtime, client) =
        start_controller(target, f.memory.clone(), Admission, true).unwrap();
    client.wait_for_first_attempt();
    assert_eq!(
        prepare_private_metadata(&f.target, &origin, &f.memory)
            .unwrap()
            .committed(),
        Some(initial_commit)
    );
    let next_commit = interrupt();
    assert_eq!(
        client.request(Trigger::Health, true),
        RequestDisposition::Enqueued
    );
    assert_eq!(
        client.request(Trigger::Health, false),
        RequestDisposition::Enqueued
    );
    assert!(client.confirm_and_wait());
    assert_eq!(
        prepare_private_metadata(&f.target, &origin, &f.memory)
            .unwrap()
            .committed(),
        Some(next_commit)
    );
    runtime.stop_and_join();
    assert_eq!(std::fs::read(&legacy.database).unwrap(), b"legacy database");
    assert_eq!(std::fs::read(&legacy.manifest).unwrap(), b"legacy manifest");
}

fn address(number: u64) -> CursorAddress {
    let mut bytes = [0; ADDRESS_BYTES];
    bytes[..8].copy_from_slice(&number.to_be_bytes());
    CursorAddress(bytes)
}
#[test]
fn dc_cursor_restart_blocked_first_and_category_rotation() {
    let mut cursor = MaintenanceCursor::new([42; 32]);
    let mut seen = std::collections::BTreeSet::new();
    for _ in 0..510 {
        cursor = MaintenanceCursor::decode(&cursor.encode(), [42; 32]).unwrap();
        let mut selection = cursor.selection();
        // Reverse order falsifies dependence on directory enumeration order.
        for n in (0..250).rev() {
            selection.observe(WorkCategory::Canonical, address(n));
        }
        selection.observe(WorkCategory::Run, address(999));
        let (category, candidate) = selection.selected().unwrap();
        cursor.inspected(category, candidate); // candidate 0 remains blocked.
        if category == WorkCategory::Canonical {
            seen.insert(candidate);
        }
    }
    // Alternating categories prevents the large canonical namespace from
    // starving even one blocked run, while canonical resumes after blocked0.
    assert_eq!(seen.len(), 250);
    assert!(seen.contains(&address(249)));
}
#[test]
fn dc_cursor_wrap_and_all_categories() {
    let mut cursor = MaintenanceCursor::new([1; 32]);
    for _ in 0..2 {
        for expected in 0..CATEGORIES {
            let mut selection = cursor.selection();
            for index in (0..CATEGORIES).rev() {
                selection.observe(WorkCategory::from_index(index), address(1));
            }
            let (category, selected) = selection.selected().unwrap();
            assert_eq!(category as usize, expected);
            cursor.inspected(category, selected);
        }
    }
    assert!(MaintenanceCursor::new([1; 32])
        .selection()
        .selected()
        .is_none());
}
#[test]
fn dc_cursor_full_generation_address_and_short_adapter() {
    assert_eq!(CURSOR_BYTES, 1105);
    let short = [7; 64];
    assert_eq!(CursorAddress::from_short(short).as_short(), Some(short));
    let long = CursorAddress([b'g'; ADDRESS_BYTES]);
    assert_eq!(long.as_short(), None);
    let mut cursor = MaintenanceCursor::new([3; 32]);
    cursor.inspected(WorkCategory::Generation, long);
    let decoded = MaintenanceCursor::decode(&cursor.encode(), [3; 32]).unwrap();
    assert_eq!(decoded.after(WorkCategory::Generation), Some(long));
    let mut old_version = cursor.encode();
    old_version[..8].copy_from_slice(b"CGMC0001");
    let hash = Sha256::digest(&old_version[..BODY_BYTES]);
    old_version[BODY_BYTES..].copy_from_slice(&hash);
    assert!(matches!(
        MaintenanceCursor::decode(&old_version, [3; 32]),
        Err(CursorFailure::Corrupt)
    ));
}
#[test]
fn dc_measurement_foreign_json_is_unknown_not_retained_coordination() {
    let root = std::env::temp_dir().join(format!(
        "maintenance-unknown-json-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir(&root).unwrap();
    let path = root.join("caller-owned.json");
    let bytes = b"unregistered caller bytes";
    std::fs::write(&path, bytes).unwrap();
    let target = MaintenanceTarget {
        repository_root: root.clone(),
        state_root: root.clone(),
        storage_root: None,
        direct_pair: None,
        config_path: None,
    };
    let memory = CleanupMemory::new(1024 * 1024).unwrap();
    let (_, _, complete, _, unknown, deferred) =
        observe_bytes_for_test(&target, &memory, &|| false).unwrap();
    assert_eq!(unknown.logical_bytes, Some(bytes.len() as u64));
    assert_eq!(deferred.logical_bytes, None);
    assert!(!complete);
    assert_eq!(std::fs::read(path).unwrap(), bytes);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn dc_measurement_untraversed_subtree_has_unknown_sizes() {
    let root = std::env::temp_dir().join(format!(
        "maintenance-unknown-subtree-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(root.join("foreign-directory")).unwrap();
    let payload = root.join("foreign-directory/untouched.bin");
    std::fs::write(&payload, b"unregistered subtree bytes").unwrap();
    let target = MaintenanceTarget {
        repository_root: root.clone(),
        state_root: root.clone(),
        storage_root: None,
        direct_pair: None,
        config_path: None,
    };
    let memory = CleanupMemory::new(1024 * 1024).unwrap();
    let observation = measurement::observe(&target, &memory, &|| false).unwrap();
    assert!(!observation.complete);
    assert_eq!(observation.total.logical, None);
    assert_eq!(observation.total.allocated, None);
    assert_eq!(observation.unknown.logical, None);
    assert_eq!(
        std::fs::read(payload).unwrap(),
        b"unregistered subtree bytes"
    );
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn dc_cursor_codec_corruption_and_recreated_root() {
    let cursor = MaintenanceCursor::new([3; 32]);
    let mut bytes = cursor.encode();
    assert!(matches!(
        MaintenanceCursor::decode(&bytes, [4; 32]),
        Err(CursorFailure::DifferentInstallation)
    ));
    bytes[100] ^= 1;
    assert!(matches!(
        MaintenanceCursor::decode(&bytes, [3; 32]),
        Err(CursorFailure::Corrupt)
    ));
}
