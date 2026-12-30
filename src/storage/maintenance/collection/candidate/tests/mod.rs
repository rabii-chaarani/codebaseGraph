use super::worker::WorkerRecovery;
use super::*;
use crate::storage::maintenance::lifecycle::{
    admission::tests::Fixture,
    controls::{WorkspaceRegistration, WorkspaceStartupBinding},
};
#[test]
fn candidate_recovers_interrupted_role_control_before_parsing_legacy_payload() {
    use {
        crate::storage::maintenance::collection::candidate,
        crate::storage::maintenance::collection::candidate::CandidatePreparationState,
        crate::storage::maintenance::collection::candidate::CandidateReport,
    };
    use {
        crate::storage::maintenance::lifecycle::admission::prepare_metadata_control,
        crate::storage::maintenance::lifecycle::admission::prepare_private_metadata,
        crate::storage::maintenance::lifecycle::admission::prepare_target_binding,
        crate::storage::maintenance::lifecycle::admission::tests::Fixture,
        crate::storage::maintenance::lifecycle::admission::with_private_metadata,
    };
    for cut in 1..=2 {
        let mut f = Fixture::new();
        f.target.storage_root = Some(f.layout.storage_root().to_owned());
        let origin = f.prepared().origin_scope();
        let old = b"CGLEG001 original role control";
        let intended = b"CGLEG001 intended role control";
        let mut metadata = prepare_private_metadata(&f.target, &origin, &f.memory).unwrap();
        let initial =
            prepare_metadata_control(&origin, metadata.committed().unwrap(), old, &f.memory)
                .unwrap();
        with_private_metadata(
            &mut metadata,
            &mut MutationGrant::for_test(100, std::time::Duration::from_secs(10)),
            initial.effects(),
            &mut |mutation, grant| mutation.publish_control(&initial, grant),
        )
        .unwrap();
        drop(metadata);
        let mut metadata = prepare_private_metadata(&f.target, &origin, &f.memory).unwrap();
        let update =
            prepare_metadata_control(&origin, metadata.committed().unwrap(), intended, &f.memory)
                .unwrap();
        crate::storage::maintenance::tests::interrupt_metadata(&mut metadata, &update, cut);
        drop(metadata);
        f.unlocked();
        let binding = prepare_target_binding(&f.target, &f.memory).unwrap();
        let mut state = CandidatePreparationState::default();
        let mut report = CandidateReport::default();
        let prepared = candidate::prepare_candidate_with_state(
            &f.target,
            &binding,
            &mut state,
            &f.memory,
            &|| false,
            &mut report,
        )
        .unwrap()
        .expect("interrupted role metadata requires a recovery candidate");
        candidate::advance_candidate(
            prepared.borrow_hot_frame(),
            &mut MutationGrant::for_test(100, std::time::Duration::from_secs(10)),
            None,
        )
        .unwrap();
        drop(prepared);
        let recovered = prepare_private_metadata(&f.target, &origin, &f.memory).unwrap();
        assert_eq!(recovered.committed(), Some(update.next()));
        assert_eq!(recovered.payload(), Some(intended.as_slice()));
        assert_eq!(f.epoch().counter(), 0);
    }
}

#[test]
fn managed_confirmation_remains_pending_until_legacy_enrollment() {
    use {
        crate::storage::maintenance::lifecycle::admission::prepare_target_binding,
        crate::storage::maintenance::lifecycle::admission::tests::Fixture,
    };
    let mut f = Fixture::new();
    f.target.storage_root = Some(f.layout.storage_root().to_owned());
    let binding = prepare_target_binding(&f.target, &f.memory).unwrap();
    let mut state = CandidatePreparationState::default();
    state.set_legacy_interest(true);
    let mut report = CandidateReport::default();
    assert!(prepare_candidate_with_state(
        &f.target,
        &binding,
        &mut state,
        &f.memory,
        &|| false,
        &mut report,
    )
    .unwrap()
    .is_none());
    assert!(state.legacy_interest);
    assert!(report.pending && report.deferred);
    assert_ne!(report.reasons & (1 << 3), 0);
}

#[test]
fn prepared_candidate_crossings_keep_large_state_indirect() {
    assert!(std::mem::size_of::<PreparedCandidate>() < 2048);
    assert!(std::mem::size_of::<Work>() < 4096);
    eprintln!(
        "S3 requested layout: PreparedCandidate={} Work={} Canonical={} Metadata={}",
        std::mem::size_of::<PreparedCandidate>(),
        std::mem::size_of::<Work>(),
        std::mem::size_of::<crate::storage::maintenance::lifecycle::admission::PreparedCanonical>(),
        std::mem::size_of::<
            crate::storage::maintenance::lifecycle::admission::PreparedPrivateMetadata,
        >()
    );
}
#[test]
fn candidate_reason_codes_are_fixed_and_reports_do_not_invent_measurements() {
    let r = CandidateReport::default();
    assert!(!r.observations_complete);
    assert_eq!(r.reclaimed_allocated_bytes, None);
    assert!((0..=12).all(|bit| candidate_reason(bit).is_some()));
    assert_eq!(candidate_reason(13), None);
}
#[test]
fn retirement_control_roundtrip_does_not_certify_whole_pass() {
    let id = locks::FileIdentity::from_fixed_words(1, 2);
    let scope = crate::storage::maintenance::lifecycle::admission::RootOriginBinding {
        root: id,
        coordination: id,
        cohort: id,
        publication_binding: id,
        incarnation: [3; 32],
    };
    let control = Control::decode(b"CGBUILD1", scope).unwrap();
    let encoded = control.encode();
    let decoded = Control::decode(&encoded, scope).unwrap();
    assert!(decoded.leaf.is_none());
    let mut corrupt = encoded;
    corrupt[8] = 1;
    assert!(Control::decode(&corrupt, scope).is_err());
}

#[cfg(target_os = "macos")]
#[test]
fn terminal_receipt_selection_reaches_late_directory_after_child_receipt_veto() {
    use crate::storage::maintenance::lifecycle::admission::tests::Fixture;
    use crate::storage::maintenance::lifecycle::origin;

    use std::fs;
    use std::path::Path;

    use {
        crate::storage::maintenance::lifecycle::controls,
        crate::storage::maintenance::lifecycle::controls::WorkspaceCreatedDirectory,
    };

    let f = Fixture::new();
    let (root, abort) = registered_worker(&f);

    let create_directory = |path: &Path| {
        let output = WorkspaceCreatedDirectory::create_new(path)
            .unwrap()
            .expect("registered workspace directory output");
        let binding = output.origin_binding();
        crate::storage::maintenance::lifecycle::origin::record_created_workspace_directory(&output)
            .unwrap();
        let receipt = controls::workspace_origin_name(
            &binding.scope.incarnation,
            binding.parent,
            binding.output,
            &binding.operation,
        );
        let identity = binding.output;
        drop(output);
        (receipt, identity)
    };

    let mut fillers = Vec::new();
    for index in 0..161 {
        let path = root.join(format!("output-{index:03}"));
        let (receipt, identity) = create_directory(&path);
        fs::write(path.join("retain"), b"ineligible").unwrap();
        fillers.push((path, receipt, identity));
    }
    // Without the child-receipt veto this smallest receipt would win.
    let parent_index = fillers
        .iter()
        .enumerate()
        .min_by_key(|(_, (_, receipt, _))| *receipt)
        .unwrap()
        .0;
    let (parent_path, parent_receipt, parent_id) = fillers.remove(parent_index);
    fs::remove_file(parent_path.join("retain")).unwrap();
    let child = parent_path.join("retired-child");
    let _ = create_directory(&child);
    fs::remove_dir(&child).unwrap();

    // Observe native order rather than assume APFS ordering. The selected
    // target lies well beyond the first 4096-byte native result batch.
    let root_pin =
        RootedDirectory::open_readonly_root(&root, locks::path_identity(&root).unwrap()).unwrap();
    let registry = root_pin
        .open_directory_readonly(b".workspace-origins")
        .unwrap();
    let mut order = Vec::new();
    registry
        .visit_entries(&mut [0; 4096], &mut |entry| {
            if entry.len() == 64 {
                let mut name = [0; 64];
                name.copy_from_slice(entry);
                order.push(name);
            }
            Ok(())
        })
        .unwrap();
    let position = |name: &[u8; 64]| order.iter().position(|seen| seen == name);
    let (target_path, target_receipt, target_id) = fillers
        .iter()
        .find(|(_, receipt, _)| position(receipt).is_some_and(|index| index > 128))
        .expect("160 fillers cannot all fit in the first 129 entries");
    let target_position = position(target_receipt).unwrap();
    assert!(target_position > 128);
    assert!(parent_receipt < *target_receipt);
    assert!(parent_path.is_dir());
    assert!(!parent_path.join("retired-child").exists());
    assert_eq!(fs::read_dir(&parent_path).unwrap().count(), 0);
    fs::remove_file(target_path.join("retain")).unwrap();

    abort();

    let ready = controls::prepare_terminal_workspace_boxed(&root, &f.domain, &f.memory).unwrap();
    let scope = ready.origin_scope();
    assert!(
        workspace_has_child_receipts(&registry, parent_id, scope, &f.memory, &|| false).unwrap()
    );
    drop(registry);
    drop(root_pin);

    let mut report = CandidateReport::default();
    assert!(matches!(
        prepare_terminal_output(ready, &f.memory, &|| true, &mut report),
        Err(CandidateError::Io(std::io::ErrorKind::Interrupted))
    ));
    assert!(parent_path.is_dir());
    let ready = controls::prepare_terminal_workspace_boxed(&root, &f.domain, &f.memory).unwrap();
    let selected = prepare_terminal_output(ready, &f.memory, &|| false, &mut report)
        .unwrap()
        .expect("selection must continue after the parent receipt is vetoed");
    assert_eq!(selected.origin().binding.output, *target_id);
    assert!(selected.origin().directory);
    let selected_name =
        &selected.origin().binding.name[..selected.origin().binding.name_len as usize];
    assert_eq!(
        selected_name,
        target_path.file_name().unwrap().as_encoded_bytes()
    );
    assert!(parent_path.is_dir());
}

#[test]
fn candidate_control_rejects_retirement_leaf_from_another_scope() {
    use crate::storage::maintenance::collection::journal::{RetirementLeaf, RetirementStage};
    use crate::storage::maintenance::lifecycle::admission::RootOriginBinding;
    use crate::storage::maintenance::MaintenanceCursor;

    let id = locks::FileIdentity::from_fixed_words(7, 11);
    let scope = RootOriginBinding {
        root: id,
        coordination: id,
        cohort: id,
        publication_binding: id,
        incarnation: [8; 32],
    };
    let leaf = RetirementLeaf {
        stage: RetirementStage::AppendIntent,
        source_epoch: 91,
        stage_generation: 0,
        stream_offset: 0,
        key: [0xab; 32],
        directory: id,
        payload: id,
        receipt: id,
        scope: RootOriginBinding {
            cohort: locks::FileIdentity::from_fixed_words(9, 13),
            ..scope
        },
        operation: [9; 32],
        byte_len: 10,
        digest: [17; 32],
        directory_created: true,
        receipt_digest: [19; 32],
        source_kind: 0,
        source_name: [0; 134],
    };
    let control = Control {
        leaf: Some(leaf),
        cursor: MaintenanceCursor::new(scope.incarnation),
    };
    let encoded = control.encode();
    assert!(matches!(
        idle_control_cursor(&encoded, leaf.scope),
        Ok(None)
    ));
    assert!(matches!(
        idle_control_cursor(&encoded, scope),
        Err(CandidateError::Stale)
    ));
}

#[test]
fn candidate_stream_verifies_the_exact_initial_leaf_record() {
    use crate::storage::maintenance::collection::journal::{RetirementLeaf, RetirementStage};
    use crate::storage::maintenance::lifecycle::admission::tests::Fixture;
    let fixture = Fixture::new();
    let scope = fixture.prepared().origin_scope();
    let id = scope.root;
    let path = fixture.layout.artifacts_root();
    let root = RootedDirectory::open_readonly_root(&path, id).unwrap();
    let mut leaf = RetirementLeaf {
        stage: RetirementStage::AppendIntent,
        source_epoch: 91,
        stage_generation: 0,
        stream_offset: 0,
        key: [0xab; 32],
        directory: id,
        payload: id,
        receipt: id,
        scope,
        operation: [9; 32],
        byte_len: 10,
        digest: [17; 32],
        directory_created: true,
        receipt_digest: [19; 32],
        source_kind: 0,
        source_name: [0; 134],
    };

    std::fs::write(path.join(".publication.stream"), stream_frame(&leaf)).unwrap();
    leaf.stage = RetirementStage::Detached;
    leaf.stage_generation = 2;
    assert!(verify_stream(&root, &leaf).is_ok());
    leaf.operation[0] ^= 1;
    assert!(matches!(
        verify_stream(&root, &leaf),
        Err(CandidateError::InvalidEvidence)
    ));
}

#[test]
fn terminal_workspace_parent_rejects_a_replaced_ancestor() {
    use crate::storage::maintenance::lifecycle::admission::tests::Fixture;
    let fixture = Fixture::new();
    let workspace = fixture.target.state_root.join("workspace-path");
    std::fs::create_dir_all(workspace.join("parent/child")).unwrap();
    let root =
        RootedDirectory::open_readonly_root(&workspace, locks::path_identity(&workspace).unwrap())
            .unwrap();
    let wanted = locks::path_identity(&workspace.join("parent/child")).unwrap();
    let path = find_workspace_parent(&root, wanted, &fixture.memory, &|| false)
        .unwrap()
        .unwrap();
    assert_eq!(
        workspace_parent(&root, &path).unwrap().unwrap().identity(),
        wanted
    );
    std::fs::rename(workspace.join("parent"), workspace.join("moved")).unwrap();
    std::fs::create_dir_all(workspace.join("parent/child")).unwrap();
    assert!(
        matches!(workspace_parent(&root, &path), Err(error) if error.kind() == std::io::ErrorKind::InvalidData)
    );
}

#[test]
fn terminal_output_rejects_a_different_partial_retirement_frame() {
    use crate::storage::maintenance::lifecycle::admission::tests::Fixture;
    use crate::storage::maintenance::lifecycle::controls::{self, WorkspaceCreatedDirectory};
    use crate::storage::maintenance::lifecycle::origin::record_created_workspace_directory;

    use std::fs::{self, OpenOptions};
    use std::io::Write;

    let f = Fixture::new();
    let (root, abort) = registered_worker(&f);

    let output_path = root.join("retained-directory");
    let output = WorkspaceCreatedDirectory::create_new(&output_path)
        .unwrap()
        .unwrap();
    let binding = output.origin_binding();
    record_created_workspace_directory(&output).unwrap();
    let receipt = controls::workspace_origin_name(
        &binding.scope.incarnation,
        binding.parent,
        binding.output,
        &binding.operation,
    );
    let receipt_path = root
        .join(".workspace-origins")
        .join(std::str::from_utf8(&receipt).unwrap());
    drop(output);
    abort();

    let prepare =
        || controls::prepare_terminal_workspace_boxed(&root, &f.domain, &f.memory).unwrap();
    let mut report = CandidateReport::default();
    assert!(
        prepare_terminal_output(prepare(), &f.memory, &|| false, &mut report)
            .unwrap()
            .is_some()
    );
    OpenOptions::new()
        .append(true)
        .open(&receipt_path)
        .unwrap()
        .write_all(b"X")
        .unwrap();
    let mut report = CandidateReport::default();
    assert!(
        prepare_terminal_output(prepare(), &f.memory, &|| false, &mut report)
            .unwrap()
            .is_none()
    );
    assert!(report.unknown);
    assert!(output_path.is_dir());
    assert_eq!(fs::metadata(receipt_path).unwrap().len(), 1025);
}

fn registered_worker(
    f: &crate::storage::maintenance::lifecycle::admission::tests::Fixture,
) -> (std::path::PathBuf, impl FnOnce() + '_) {
    use crate::storage::{
        layout::{create_fresh_reference_root, generation::managed_generation_id},
        maintenance::lifecycle::{
            controls::{WorkspaceDisposition, WorkspaceRegistration},
            ownership::ReferenceMutation,
        },
    };
    use std::fs;
    let workspace_base = f
        .domain
        .workspace_registry(2, Some(&f.target.state_root))
        .expect("managed worker registry");
    fs::create_dir_all(&workspace_base).unwrap();
    let root = workspace_base.join(format!("worker-{}", managed_generation_id()));
    let fresh = create_fresh_reference_root(&root).unwrap().unwrap();
    let anchor = RootedDirectory::open(&root, fresh.identity()).unwrap();
    let owner = locks::create_new_coordination_in(&anchor, b"lease.lock", &root.join("lease.lock"))
        .unwrap();
    let creation_mutation = ReferenceMutation::begin_in_domain(&f.domain).unwrap();
    let startup = locks::open_shared_coordination(&f.domain.workspace_startup_path()).unwrap();
    let registration =
        WorkspaceRegistration::create(&fresh, &f.domain, &creation_mutation, &owner, 2)
            .unwrap()
            .expect("fresh worker registration");
    drop((startup, creation_mutation));
    (root, move || {
        let mutation = ReferenceMutation::begin_in_domain(&f.domain).unwrap();
        registration
            .terminal(&owner, &mutation, WorkspaceDisposition::AbortedNotPublished)
            .unwrap();
        drop((mutation, owner, anchor, fresh));
    })
}

#[test]
fn worker_recovery_requires_exact_registered_incarnation_and_released_owner() {
    let f = Fixture::new();
    let (root, owner) = registered_worker(&f);
    let startup = WorkspaceStartupBinding::discover(&root).unwrap().unwrap();
    assert_eq!(
        WorkspaceRegistration::recover_finished_worker(&root, &f.domain, &startup),
        WorkerRecovery::Busy
    );
    assert!(root.exists());
    drop(owner);
    let (other, other_owner) = registered_worker(&f);
    drop(other_owner);
    assert_eq!(
        WorkspaceRegistration::recover_finished_worker(&other, &f.domain, &startup),
        WorkerRecovery::Retained
    );
    assert!(other.exists());
    let other_domain = Fixture::new();
    assert_eq!(
        WorkspaceRegistration::recover_finished_worker(&root, &other_domain.domain, &startup),
        WorkerRecovery::Retained
    );
    assert!(root.exists());
    assert_eq!(
        WorkspaceRegistration::recover_finished_worker(&root, &f.domain, &startup),
        WorkerRecovery::Collected
    );
    assert!(!root.exists());
}

#[test]
fn worker_recovery_retries_mutation_contention_only_while_building() {
    let f = Fixture::new();
    let (root, startup) = interrupted_worker(&f);
    let (terminal, abort) = registered_worker(&f);
    let sealed = WorkspaceStartupBinding::discover(&terminal)
        .unwrap()
        .unwrap();
    abort();
    let lock = locks::try_open_existing_locked(
        &f.domain.artifact_root().join(".use.lock"),
        locks::LockMode::Exclusive,
    )
    .unwrap()
    .unwrap();
    assert_eq!(
        WorkspaceRegistration::recover_finished_worker(&root, &f.domain, &startup),
        WorkerRecovery::Busy
    );
    assert_eq!(
        WorkspaceRegistration::recover_finished_worker(&terminal, &f.domain, &sealed),
        WorkerRecovery::Retained
    );
    assert!(root.exists() && terminal.exists());
    drop(lock);
    assert_eq!(
        WorkspaceRegistration::recover_finished_worker(&root, &f.domain, &startup),
        WorkerRecovery::Collected
    );
    assert!(!root.exists());
}

#[test]
fn worker_recovery_finishes_prior_intent_before_current_worker() {
    use crate::storage::maintenance::collection::budget::MutationGrant;
    use crate::storage::maintenance::lifecycle::{controls, workspace_gate as gate};
    let f = Fixture::new();
    let (prior, close) = registered_worker(&f);
    close();
    let (current, owner) = registered_worker(&f);
    let startup = WorkspaceStartupBinding::discover(&current)
        .unwrap()
        .unwrap();
    drop(owner);
    let mut ready =
        controls::prepare_terminal_workspace_boxed(&prior, &f.domain, &f.memory).unwrap();
    let mut initial =
        gate::prepare_workspace_root_removal_boxed(&prior, &f.domain, Some(&ready), &f.memory)
            .unwrap();
    gate::begin_workspace_root_removal(&mut ready, &mut initial, &mut MutationGrant::start())
        .unwrap();
    drop((initial, ready));
    assert_eq!(
        WorkspaceRegistration::recover_finished_worker(&current, &f.domain, &startup),
        WorkerRecovery::Collected
    );
    assert!(!prior.exists() && !current.exists());
}

#[test]
fn worker_recovery_retries_held_startup_and_writers_gates() {
    for startup_gate in [true, false] {
        let f = Fixture::new();
        let (root, startup) = interrupted_worker(&f);
        let path = if startup_gate {
            f.domain.workspace_startup_path()
        } else {
            root.join(".workspace-writers.lock")
        };
        let lock = locks::open_existing_shared_coordination(&path).unwrap();
        let recover = || WorkspaceRegistration::recover_finished_worker(&root, &f.domain, &startup);
        assert_eq!(recover(), WorkerRecovery::Busy);
        assert!(root.exists());
        drop(lock);
        assert_eq!(recover(), WorkerRecovery::Collected);
        assert!(!root.exists());
    }
}

fn interrupted_worker(f: &Fixture) -> (std::path::PathBuf, WorkspaceStartupBinding) {
    let (root, owner) = registered_worker(f);
    let startup = WorkspaceStartupBinding::discover(&root).unwrap().unwrap();
    drop(owner);
    (root, startup)
}
