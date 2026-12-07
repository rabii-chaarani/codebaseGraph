use super::control::{Control, LEAF_INTENT};
use super::*;
use crate::storage::inventory::MaintenanceTarget;
use crate::storage::locks::{self, FixedControlError, FixedControlProblem};
use crate::storage::maintenance::MaintenanceCursor;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MutationGrant,
};
use {
    crate::storage::maintenance::lifecycle::admission,
    crate::storage::maintenance::lifecycle::admission::RootOriginBinding,
};
use {
    crate::storage::maintenance::lifecycle::ownership::ReferenceDomain,
    crate::storage::maintenance::lifecycle::ownership::ReferenceEpoch,
};
fn observed_epoch(domain: &ReferenceDomain) -> ReferenceEpoch {
    match crate::storage::maintenance::lifecycle::ownership::observe_reference_epoch(domain)
        .unwrap()
    {
        crate::storage::maintenance::lifecycle::ownership::EpochObservation::Verified(epoch) => {
            epoch
        }
        other => panic!("actual epoch unavailable: {other:?}"),
    }
}
#[test]
fn generation_role_control_rejects_foreign_or_noncanonical_fields() {
    let scope = RootOriginBinding {
        root: locks::FileIdentity::from_fixed_words(1, 2),
        coordination: locks::FileIdentity::from_fixed_words(3, 4),
        cohort: locks::FileIdentity::from_fixed_words(5, 6),
        publication_binding: locks::FileIdentity::from_fixed_words(7, 8),
        incarnation: [9; 32],
    };
    let mut generation = [0; 128];
    generation[..3].copy_from_slice(b"old");
    let control = Control {
        stage: LEAF_INTENT,
        selected: 0,
        source_epoch: 3,
        operation: [1; 32],
        proof_digest: [2; 32],
        generation,
        generation_len: 3,
        cursor: MaintenanceCursor::new(scope.incarnation),
    };
    let wire = control.encode();
    assert!(Control::decode(&wire, scope).is_ok());
    let mut corrupt = wire;
    corrupt[9] = 13;
    assert!(Control::decode(&corrupt, scope).is_err());
    let mut corrupt = wire;
    corrupt[91] = 1;
    assert!(Control::decode(&corrupt, scope).is_err());
    let first = control.tombstone();
    assert_eq!(&first[..9], b".retired-");
    assert!(first[9..].iter().all(|b| b.is_ascii_hexdigit()));
    let mut next = Control::decode(&wire, scope).unwrap();
    next.selected = 1;
    assert_ne!(first, next.tombstone());
}

#[test]
fn dc_generation_engine_actual_cold_progress_preserves_both_reader_generations() {
    use crate::api::{execute_materialization, MaterializeOptions};
    let mut nonce = [0; 16];
    getrandom::fill(&mut nonce).unwrap();
    let base = std::env::temp_dir().join(format!(
        "dc-generation-engine-{:032x}",
        u128::from_le_bytes(nonce)
    ));
    std::fs::create_dir_all(base.join("src")).unwrap();
    let base = std::fs::canonicalize(base).unwrap();
    let storage = base.join(".codebaseGraph/storage");
    std::fs::write(base.join("src/lib.rs"), "pub fn original_generation() {}\n").unwrap();
    let options = MaterializeOptions {
        source_root: Some(base.clone()),
        storage_root: Some(storage.clone()),
        mode: "full".into(),
        parallel: false,
        use_git: false,
        ..MaterializeOptions::default()
    };
    let (_, first) = execute_materialization(&options).unwrap();
    let first = first.active_generation.unwrap();
    let layout = crate::storage::layout::managed::ManagedLayout::new(&storage);
    let store = crate::storage::managed::ManagedStore::new(layout.clone());
    let old_reader = store.open_read().unwrap();
    std::fs::write(
        base.join("src/lib.rs"),
        "pub fn replacement_generation() { let _value = 2; }\n",
    )
    .unwrap();
    let (_, second) = execute_materialization(&options).unwrap();
    let second = second.active_generation.unwrap();
    assert_ne!(first, second);
    std::fs::write(
        base.join(".codebaseGraph/config.json"),
        serde_json::to_vec(&serde_json::json!({"schema_version":3,"storage_root":storage}))
            .unwrap(),
    )
    .unwrap();
    let target = MaintenanceTarget {
        repository_root: base.clone(),
        state_root: base.join(".codebaseGraph"),
        storage_root: Some(storage.clone()),
        direct_pair: None,
        config_path: None,
    };
    let domain = ReferenceDomain::managed(&layout).unwrap();
    let memory = CleanupMemory::new(8 * 1024 * 1024).unwrap();
    let mut blocked = false;
    for _ in 0..8 {
        let binding = admission::prepare_target_binding(&target, &memory).unwrap();
        let epoch = observed_epoch(&domain);
        let mut state = GenerationPreparationState::default();
        let mut work = prepare_work(
            &target,
            &binding,
            &domain,
            &epoch,
            &mut state,
            &memory,
            &|| false,
        )
        .unwrap()
        .expect("actual final generation work");
        match work.advance(&mut MutationGrant::start(), None) {
            Err(FixedControlError::Invalid(FixedControlProblem::Busy)) => {
                blocked = true;
                break;
            }
            Ok(_) => finish_work(&mut work, &mut state),
            Err(error) => {
                panic!("generation preparation failed before reader exclusion: {error:?}")
            }
        }
    }
    assert!(blocked, "old reader must block the actual role detach");
    assert!(layout.generation(&first).unwrap().db_path().exists());
    drop(old_reader);
    // The protected current generation remains actually open throughout
    // all old-generation effects, including native-family lock retirement.
    let current_reader = store.open_read().unwrap();
    assert_eq!(current_reader.generation_id, second);
    let mut completed = false;
    let cuts = [
        fault::Cut::AfterDetach,
        fault::Cut::AfterUnlink,
        fault::Cut::AfterRootRemoval,
        fault::Cut::AfterDurableDone,
    ];
    let fault_root = locks::path_identity(domain.artifact_root()).unwrap();
    let mut cut_index = 0;
    for _ in 0..128 {
        let binding = admission::prepare_target_binding(&target, &memory).unwrap();
        let epoch = observed_epoch(&domain);
        // Recreate every warm owner on purpose: only actual durable
        // control+cohort facts and reacquired role guards can make progress.
        let mut state = GenerationPreparationState::default();
        let Some(mut work) = prepare_work(
            &target,
            &binding,
            &domain,
            &epoch,
            &mut state,
            &memory,
            &|| false,
        )
        .unwrap() else {
            completed = true;
            break;
        };
        let arm = cuts.get(cut_index).map(|cut| fault::arm(fault_root, *cut));
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            work.advance(&mut MutationGrant::start(), None)
        })) {
            Ok(Ok(_)) => finish_work(&mut work, &mut state),
            Ok(Err(FixedControlError::Grant(_))) => {}
            Ok(Err(error)) => panic!("cold generation progress failed: {error:?}"),
            Err(payload) => {
                let is_cut = payload
                    .downcast_ref::<String>()
                    .is_some_and(|message| message.starts_with("actual generation durable cut:"));
                if !is_cut {
                    std::panic::resume_unwind(payload);
                }
                cut_index += 1;
            }
        }
        drop(arm);
    }
    assert!(
        completed,
        "bounded cold attempts must complete the original cohort and reset only its stream"
    );
    assert_eq!(
        cut_index,
        cuts.len(),
        "all actual durable generation cut points must be replayed"
    );
    assert!(!layout.generation(&first).unwrap().root().exists());
    assert!(layout.generation(&second).unwrap().db_path().exists());
    assert_eq!(store.open_read().unwrap().generation_id, second);
    assert!(memory.peak() <= 8 * 1024 * 1024);
    drop(current_reader);
    drop(store);
    std::fs::remove_dir_all(base).unwrap();
}
