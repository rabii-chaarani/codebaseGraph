use super::*;
use crate::storage::inventory::{measurement, MaintenanceTarget};
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MutationGrant,
};
use {
    crate::storage::maintenance::collection::scheduler::MaintenanceAdmission,
    crate::storage::maintenance::collection::scheduler::RequestDisposition,
    crate::storage::maintenance::collection::scheduler::Trigger,
};
#[test]
fn direct_confirmation_ingress_does_not_pin_legacy_source_or_block_recovery() {
    use super::super::inventory::DirectPair;
    use super::super::layout::direct::DirectLayout;
    use {
        crate::storage::maintenance::lifecycle::admission::prepare_canonical,
        crate::storage::maintenance::lifecycle::admission::prepare_metadata_control,
        crate::storage::maintenance::lifecycle::admission::prepare_private_metadata,
        crate::storage::maintenance::lifecycle::admission::tests::Fixture,
        crate::storage::maintenance::lifecycle::admission::with_private_metadata,
        crate::storage::maintenance::lifecycle::admission::METADATA_WRITE_CUT,
    };
    use {
        crate::storage::maintenance::lifecycle::ownership::EpochObservation,
        crate::storage::maintenance::lifecycle::ownership::ReferenceDomain,
    };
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
        crate::storage::maintenance::lifecycle::ownership::observe_reference_epoch(&domain)
            .unwrap()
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
