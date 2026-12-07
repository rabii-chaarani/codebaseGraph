use crate::storage::inventory::MaintenanceTarget;
use crate::storage::layout::managed::ManagedLayout;
use crate::storage::locks::{self, FileIdentity, RootedDirectory};
use crate::storage::maintenance::lifecycle::admission::RootOriginBinding;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MutationGrant,
};
use {
    crate::storage::maintenance::lifecycle::admission::PreparedScopedInvalidation,
    crate::storage::maintenance::lifecycle::admission::PreparedTargetBinding,
};
use {
    crate::storage::maintenance::lifecycle::generation_gate::names::component::fixed_id,
    crate::storage::maintenance::lifecycle::generation_gate::names::directory::gen_name,
};
use {
    crate::storage::maintenance::lifecycle::generation_gate::receipts::disposition::observe_generation_disposition,
    crate::storage::maintenance::lifecycle::generation_gate::receipts::disposition::GenerationDisposition,
};
use {
    crate::storage::maintenance::lifecycle::generation_gate::receipts::origin::count::PAYLOADS,
    crate::storage::maintenance::lifecycle::generation_gate::receipts::origin::leaf::BoundLeaf,
    crate::storage::maintenance::lifecycle::generation_gate::receipts::origin::model::Origin,
};
use {
    crate::storage::maintenance::lifecycle::ownership::ReferenceDomain,
    crate::storage::maintenance::lifecycle::ownership::ReferenceEpoch,
};

use super::admission_fault::admission_invalid;
use super::discovery::discover_generations;
use super::error::GenerationError;
use super::leaf::{
    exact::prepare_exact_generation, resume::prepare_generation_resume, PreparedGeneration,
};
use super::names::NAMES;
use super::removal::{
    prepare::prepare_generation_root_removal, GenerationRootOutcome, PreparedGenerationRootRemoval,
};
use crate::api::{execute_materialization, MaterializeOptions};
use crate::storage::maintenance::lifecycle::admission::AdmissionError;
fn epoch(domain: &ReferenceDomain) -> ReferenceEpoch {
    match crate::storage::maintenance::lifecycle::ownership::observe_reference_epoch(domain)
        .unwrap()
    {
        crate::storage::maintenance::lifecycle::ownership::EpochObservation::Verified(epoch) => {
            epoch
        }
        other => panic!("actual reference epoch unavailable: {other:?}"),
    }
}
#[test]
fn generation_preparation_keeps_admission_images_out_of_fixed_owner_layout() {
    // The worker remains 256 KiB on every platform. These fixed owner
    // envelopes must carry charged handles, not embed/copy large admission
    // scratch images above configuration, inventory and payload validation.
    assert!(std::mem::size_of::<PreparedGeneration>() <= 1024);
    assert!(std::mem::size_of::<PreparedGenerationRootRemoval>() <= 4096);
    assert!(
        std::mem::size_of::<PreparedGeneration>() < std::mem::size_of::<PreparedTargetBinding>()
    );
    assert!(
        std::mem::size_of::<PreparedGeneration>()
            < std::mem::size_of::<PreparedScopedInvalidation>()
    );
}

#[test]
fn dc_generation_actual_publication_closed_role_lease_stale_and_resume_after_db_detach() {
    let base = std::env::temp_dir().join(format!(
        "dc-gen-public-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(base.join("src")).unwrap();
    let base = std::fs::canonicalize(base).unwrap();
    std::fs::write(base.join("src/lib.rs"), "pub fn first_version() {}\n").unwrap();
    let storage = base.join(".codebaseGraph/storage");
    let options = MaterializeOptions {
        source_root: Some(base.clone()),
        storage_root: Some(storage.clone()),
        mode: "full".into(),
        parallel: false,
        use_git: false,
        ..MaterializeOptions::default()
    };
    let (_, first) =
        execute_materialization(&options).expect("actual first managed public producer");
    let first_id = first.active_generation.unwrap();
    let layout = ManagedLayout::new(&storage);
    let store = crate::storage::managed::ManagedStore::new(layout.clone());
    let old_reader = store.open_read().unwrap();
    assert_eq!(old_reader.generation_id, first_id);
    let memory = CleanupMemory::new(16 * 1024 * 1024).unwrap();
    let first_paths = layout.generation(&first_id).unwrap();
    assert_eq!(
        observe_generation_disposition(layout.storage_root(), &first_paths, &memory).unwrap(),
        GenerationDisposition::Published
    );
    std::fs::write(
        base.join("src/lib.rs"),
        "pub fn second_version() { let _value = 2; }\n",
    )
    .unwrap();
    let (_, second) = execute_materialization(&options)
        .expect("actual verified successor managed public producer");
    let second_id = second.active_generation.unwrap();
    assert_ne!(first_id, second_id);
    assert_eq!(
        observe_generation_disposition(layout.storage_root(), &first_paths, &memory).unwrap(),
        GenerationDisposition::Final
    );
    std::fs::write(
        base.join(".codebaseGraph/config.json"),
        serde_json::to_vec(&serde_json::json!({"schema_version":3,"storage_root":storage}))
            .unwrap(),
    )
    .unwrap();
    let target = MaintenanceTarget {
        repository_root: base.clone(),
        state_root: base.join(".codebaseGraph"),
        storage_root: Some(storage),
        direct_pair: None,
        config_path: None,
    };
    let domain = ReferenceDomain::managed(&layout).unwrap();
    let original = epoch(&domain);
    let mut discovered = Vec::new();
    let report = discover_generations(&target, &memory, &|| false, &mut |id| {
        discovered.push(id.to_vec());
        Ok(())
    })
    .unwrap();
    assert_eq!(report.final_generations, 1);
    assert_eq!(report.active, 1);
    assert_eq!(report.category_complete, report.unknown == 0);
    assert_eq!(discovered, vec![first_id.as_bytes().to_vec()]);
    let mut prepared = prepare_exact_generation(
        &target,
        &domain,
        &original,
        first_id.as_bytes(),
        0,
        &memory,
        &|| false,
    )
    .unwrap();
    let mut zero = MutationGrant::for_test(0, std::time::Duration::from_secs(1));
    let mut ran = false;
    assert!(prepared
        .with_admitted(&mut zero, 2, &mut |_, _| {
            ran = true;
            Ok(())
        })
        .is_err());
    assert!(!ran);
    assert_eq!(epoch(&domain), original);
    let mut grant = MutationGrant::for_test(100, std::time::Duration::from_secs(2));
    assert!(matches!(
        prepared.with_admitted(&mut grant, 2, &mut |_, _| {
            ran = true;
            Ok(())
        }),
        Err(AdmissionError::Invalid(locks::FixedControlProblem::Busy))
    ));
    assert!(!ran);
    assert_eq!(epoch(&domain), original);
    drop(old_reader);
    drop(prepared);
    std::fs::write(
        first_paths.root().join("foreign-neighbor"),
        b"foreign remains at its public address",
    )
    .unwrap();
    let neighbor = locks::path_identity(&first_paths.root().join("foreign-neighbor")).unwrap();
    let pointer = std::fs::read(layout.active_pointer_path()).unwrap();
    let mut stale = prepare_exact_generation(
        &target,
        &domain,
        &original,
        first_id.as_bytes(),
        0,
        &memory,
        &|| false,
    )
    .unwrap();
    std::fs::write(layout.active_pointer_path(), &pointer).unwrap();
    let mut grant = MutationGrant::for_test(100, std::time::Duration::from_secs(2));
    assert!(stale
        .with_admitted(&mut grant, 2, &mut |_, _| panic!(
            "stale CURRENT must not admit"
        ))
        .is_err());
    assert_eq!(epoch(&domain), original);
    drop(stale);
    let before_memory = memory.used();
    let mut prepared = std::thread::Builder::new()
        .name("generation-preparation-proof".into())
        .stack_size(256 * 1024)
        .spawn({
            let target = target.clone();
            let domain = domain.clone();
            let original = original.clone();
            let memory = memory.clone();
            let first_id = first_id.clone();
            move || {
                prepare_exact_generation(
                    &target,
                    &domain,
                    &original,
                    first_id.as_bytes(),
                    0,
                    &memory,
                    &|| false,
                )
                .unwrap()
            }
        })
        .unwrap()
        .join()
        .unwrap();
    let proof = prepared.inventory().encode_proof();
    let selected = *prepared.leaf();
    // The production candidate owns journal staging. This unit exercises the
    // admitted exact leaf operation and restoration-free resume boundary;
    // its cohort comes from the actual producer, never a fabricated record.
    let mut grant = MutationGrant::for_test(100, std::time::Duration::from_secs(2));
    let advance = prepared
        .with_admitted(&mut grant, 3, &mut |mutation, grant| {
            grant.check_time()?;
            mutation.source_parent().rename_file_no_replace(
                mutation.leaf().name(),
                mutation.source_parent(),
                b".test-detached-database",
                mutation.leaf().payload,
            )?;
            grant.check_time()?;
            mutation.source_parent().sync_namespace()?;
            Ok(())
        })
        .unwrap();
    assert!(advance.after > advance.before);
    assert_eq!(prepared.source_epoch_counter(), original.counter());
    assert!(!first_paths.db_path().exists());
    assert_eq!(
        locks::path_identity(&first_paths.root().join(".test-detached-database")).unwrap(),
        selected.payload
    );
    drop(prepared);
    let current_epoch = epoch(&domain);
    assert_ne!(current_epoch.counter(), original.counter());
    let resumed = prepare_generation_resume(&target, &domain, &proof, 1, &memory, &|| false)
        .expect("full recorded cohort resumes without reopening missing native DB");
    assert_eq!(resumed.source_epoch_counter(), original.counter());
    assert_eq!(resumed.leaf().name(), b"manifest.json");
    drop(resumed);
    assert_eq!(
        locks::path_identity(&first_paths.root().join("foreign-neighbor")).unwrap(),
        neighbor
    );
    assert_eq!(
        std::fs::read(first_paths.root().join("foreign-neighbor")).unwrap(),
        b"foreign remains at its public address"
    );
    assert_eq!(store.open_read().unwrap().generation_id, second_id);
    assert!(
        crate::storage::maintenance::lifecycle::ownership::DatabaseUseLease::acquire_shared(
            &first_paths.db_path()
        )
        .is_err(),
        "actual FINAL blocks late native birth"
    );
    // Dispose every recorded remaining payload through the same admitted
    // role. The independent foreign names are kept at their public address.
    let old_dir = RootedDirectory::open(
        first_paths.root(),
        locks::path_identity(first_paths.root()).unwrap(),
    )
    .unwrap();
    old_dir
        .unlink_file(b".test-detached-database", selected.payload)
        .unwrap();
    for (index, control_name) in NAMES.iter().enumerate().take(PAYLOADS).skip(1) {
        if old_dir.open_readonly_file(control_name).is_err() {
            continue;
        }
        let mut leaf =
            prepare_generation_resume(&target, &domain, &proof, index, &memory, &|| false).unwrap();
        let mut grant = MutationGrant::for_test(100, std::time::Duration::from_secs(2));
        leaf.with_admitted(&mut grant, 2, &mut |m, g| {
            g.check_time()?;
            m.source_parent()
                .unlink_file(m.leaf().name(), m.leaf().payload)?;
            m.source_parent().sync_namespace()?;
            Ok(())
        })
        .unwrap();
    }
    let mut close =
        prepare_generation_root_removal(&target, &domain, &proof, &memory, &|| false).unwrap();
    let mut grant = MutationGrant::for_test(100, std::time::Duration::from_secs(2));
    assert!(close
        .advance(&mut grant, 0, &mut |_, _| panic!(
            "foreign sibling must prevent completion"
        ))
        .is_err());
    assert!(first_paths.root().join(".generation-origin").exists());
    assert_eq!(
        locks::path_identity(&first_paths.root().join("foreign-neighbor")).unwrap(),
        neighbor
    );
    drop(close);
    old_dir.unlink_file(b"foreign-neighbor", neighbor).unwrap();
    drop(old_dir);
    let mut interrupted =
        prepare_generation_root_removal(&target, &domain, &proof, &memory, &|| false).unwrap();
    interrupted.fail_after_transport_step(1);
    let mut grant = MutationGrant::for_test(100, std::time::Duration::from_secs(2));
    assert!(interrupted
        .advance(&mut grant, 0, &mut |_, _| panic!(
            "partial Intent must not claim root removal"
        ))
        .is_err());
    assert!(first_paths.root().join(".generation-origin").exists());
    // The complete durable Intent excludes only the named old root while
    // current native startup remains usable during required recovery.
    let current_paths = layout.generation(&second_id).unwrap();
    drop(
        crate::storage::maintenance::lifecycle::ownership::DatabaseUseLease::acquire_shared(
            &current_paths.db_path(),
        )
        .unwrap(),
    );
    drop(interrupted);
    let mut close =
        prepare_generation_root_removal(&target, &domain, &proof, &memory, &|| false).unwrap();
    let mut grant = MutationGrant::for_test(100, std::time::Duration::from_secs(2));
    let mut actual_removed = false;
    assert!(close
        .advance(&mut grant, 0, &mut |outcome, _| {
            actual_removed = matches!(outcome, GenerationRootOutcome::Removed { .. });
            Err(admission_invalid())
        })
        .is_err());
    assert!(
        actual_removed,
        "injected completion fault occurs after actual atomic empty rmdir"
    );
    assert!(!first_paths.root().exists());
    drop(close);
    let mut resume =
        prepare_generation_root_removal(&target, &domain, &proof, &memory, &|| false).unwrap();
    let mut grant = MutationGrant::for_test(100, std::time::Duration::from_secs(2));
    let mut recovered_missing = false;
    assert!(resume
        .advance(&mut grant, 0, &mut |outcome, _| {
            recovered_missing = matches!(outcome, GenerationRootOutcome::RecoveredMissing);
            Err(admission_invalid())
        })
        .is_err());
    assert!(recovered_missing,"missing-root recovery remains distinct from actual rmdir; Removing is retained until a real durable completion token");
    drop(resume);
    assert!(
        crate::storage::maintenance::lifecycle::ownership::DatabaseUseLease::acquire_shared(
            &first_paths.db_path()
        )
        .is_err()
    );
    assert!(
        !first_paths.root().exists(),
        "late native use cannot recreate removed managed parent"
    );
    assert_eq!(store.open_read().unwrap().generation_id, second_id);
    assert!(memory.used() <= before_memory);
    std::fs::remove_dir_all(base).unwrap();
}
#[test]
fn dc_generation_fixed_records_reject_corruption_and_invalid_ids_without_authority() {
    let id = FileIdentity::from_fixed_words(1, 2);
    let scope = RootOriginBinding {
        root: id,
        coordination: id,
        cohort: id,
        publication_binding: id,
        incarnation: [7; 32],
    };
    let (mut name, len) = fixed_id("producer-1").unwrap();
    let leaf = BoundLeaf {
        id,
        len: 1,
        hash: [3; 32],
        stamp_digest: [4; 32],
    };
    let mut leaves = [None; PAYLOADS];
    leaves[..4].fill(Some(leaf));
    let origin = Origin {
        generation: name,
        generation_len: len,
        scope,
        managed: id,
        writer: id,
        directory: id,
        receipt: id,
        operation: [8; 32],
        lease: id,
        family: id,
        resource: id,
        manifest_resource: id,
        native_lock: None,
        leaves,
    };
    let image = origin.encode();
    assert!(Origin::decode(&image).is_some());
    for offset in [0, 8, 16, 32, 160, 256, 304, 320, 352, 400, 2016, 2047] {
        let mut bad = image;
        bad[offset] ^= 0x80;
        assert!(Origin::decode(&bad).is_none());
    }
    name[0] = b'/';
    assert!(gen_name(&name, len).is_err());
    assert!(gen_name(&[0; 128], 255).is_err());
    assert!(fixed_id(&"x".repeat(129)).is_err());
}
#[test]
fn dc_generation_preparation_cancellation_has_no_creating_effects() {
    let memory = CleanupMemory::new(128 * 1024).unwrap();
    let path = std::path::PathBuf::from("/does-not-exist-generation-cancel");
    let target = MaintenanceTarget {
        repository_root: path.clone(),
        state_root: path.clone(),
        storage_root: Some(path),
        direct_pair: None,
        config_path: None,
    };
    assert!(matches!(
        discover_generations(&target, &memory, &|| true, &mut |_| panic!(
            "cancelled discovery must not emit"
        )),
        Err(GenerationError::Cancelled)
    ));
}
