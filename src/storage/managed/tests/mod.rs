use super::generation::unix_time_ms;
use super::reports::{ManagedJanitorReport, ManagedJanitorStage};
use super::{
    inject_managed_fault, inject_scoped_managed_sync_fault, ManagedFault, ManagedStore,
    ManagedWriteSession,
};
use crate::error::NativeError;
use crate::protocol::GraphSummary;
use crate::storage::atomic::write_json_atomically;
use crate::storage::layout::managed::ManagedLayout;
use crate::storage::locks::{try_open_locked, LockMode};
use crate::storage::run_workspace::{RunJournal, RunPhase, RunWorkspace};
use std::fs;
use std::path::PathBuf;

mod candidate_durability;
mod read_recovery;

fn store(label: &str) -> (PathBuf, ManagedStore) {
    let root = std::env::temp_dir().canonicalize().unwrap().join(format!(
        "managed-role-{label}-{}-{}",
        std::process::id(),
        unix_time_ms()
    ));
    fs::create_dir(&root).unwrap();
    (
        root.clone(),
        ManagedStore::new(ManagedLayout::new(root.join("storage"))),
    )
}
#[test]
fn managed_absent_read_probe_preserves_genuine_first_producer_root_creation() {
    let (root, store) = store("noncreating-absent-read");
    assert!(!store.layout.storage_root().exists());
    assert!(store.resolve_active_read().unwrap().is_none());
    assert!(
        !store.layout.storage_root().exists(),
        "read probe created producer namespace"
    );
    let session = store.begin_write().unwrap();
    session.abort(None).unwrap();
    assert!(
        matches!(
            crate::storage::maintenance::lifecycle::ownership::observe_reference_epoch(
                &crate::storage::maintenance::lifecycle::ownership::ReferenceDomain::managed(
                    store.layout()
                )
                .unwrap()
            )
            .unwrap(),
            crate::storage::maintenance::lifecycle::ownership::EpochObservation::Verified(_)
        ),
        "actual first producer did not initialize its fresh reference domain"
    );
    fs::remove_dir_all(root).unwrap();
}

fn prepared(store: &ManagedStore) -> ManagedWriteSession {
    let mut session = store.begin_write().unwrap();
    assert_eq!(
        session.phase_workspace_root(),
        store.layout().phase_workspace_root()
    );
    fs::write(session.candidate_db_path(), b"storage ABI fixture").unwrap();
    fs::write(session.candidate_manifest_path(), b"{}").unwrap();
    session
        .mark_ready_with_stats(&GraphSummary::default())
        .unwrap();
    session
}

#[test]
fn managed_snapshot_confirmation_requires_idle_unchanged_generation() {
    let (root, store) = store("snapshot-confirmation-idle-race");
    let mut first = prepared(&store);
    first
        .publish_with_stats_typed(&GraphSummary::default())
        .unwrap();
    first.finish_without_cleanup();

    let snapshot = store.open_read().unwrap();
    assert!(snapshot.published_at_ms > 0);
    assert!(store.confirm_unchanged(&snapshot).unwrap());

    let mut second = prepared(&store);
    assert!(!store.confirm_unchanged(&snapshot).unwrap());
    second
        .publish_with_stats_typed(&GraphSummary::default())
        .unwrap();
    second.finish_without_cleanup();
    assert!(!store.confirm_unchanged(&snapshot).unwrap());

    drop(snapshot);
    fs::remove_dir_all(root).unwrap();
}

fn leave_publishing(
    store: &ManagedStore,
    mut session: ManagedWriteSession,
    promoted: bool,
) -> PathBuf {
    let workspace = session.take_workspace().unwrap();
    workspace
        .mark_phase(RunPhase::Publishing, None, None)
        .unwrap();
    if promoted {
        let _state = store.open_state_lock(LockMode::Exclusive).unwrap();
        let published = store
            .layout
            .generation(&session.candidate.generation_id)
            .unwrap();
        store
            .promote_candidate_generation_locked(&session.candidate.paths, &published)
            .unwrap();
    }
    let root = workspace.root().to_path_buf();
    workspace.retain_for_recovery();
    session.finish_without_cleanup();
    root
}

#[test]
fn managed_read_recovery_does_not_recreate_a_partially_retired_run_lease() {
    use crate::storage::maintenance::lifecycle::workspace_gate as gate;
    use std::time::Duration;
    use {
        crate::storage::maintenance::collection::budget::CleanupMemory,
        crate::storage::maintenance::collection::budget::MutationGrant,
    };
    let (root, store) = store("noncreating-partial-retirement");
    // A genuine still-Publishing sibling forces required read recovery;
    // it must remain recoverable while another closed run is being removed.
    let sibling = leave_publishing(&store, prepared(&store), false);
    let domain =
        crate::storage::maintenance::lifecycle::ownership::ReferenceDomain::managed(store.layout())
            .unwrap();
    let mut run = RunWorkspace::create_scoped(store.layout.runs_root(), &domain, None).unwrap();
    run.set_cleanup_barrier(store.layout.phase_workspace_root())
        .unwrap();
    let retired = run.retire_for_maintenance().unwrap();
    // Isolate fixed root transport after receipt collection. Every receipt
    // here was created by this fixture, as in the root-transport unit tests.
    crate::storage::maintenance::lifecycle::ownership::tests::clear_fixture_receipts(&retired);
    let memory = CleanupMemory::new(8 * 1024 * 1024).unwrap();
    let mut terminal =
        crate::storage::maintenance::lifecycle::controls::prepare_terminal_workspace_boxed(
            &retired, &domain, &memory,
        )
        .unwrap();
    let mut initial =
        gate::prepare_workspace_root_removal(&retired, &domain, Some(&terminal), &memory).unwrap();
    let mut grant = MutationGrant::for_test(100, Duration::from_millis(100));
    gate::begin_workspace_root_removal(&mut terminal, &mut initial, &mut grant).unwrap();
    drop(initial);
    drop(terminal);
    let mut observed_gap = false;
    for _ in 0..16 {
        let mut next = gate::prepare_pending_workspace_root_removal(&domain, &memory)
            .unwrap()
            .unwrap();
        let mut grant = MutationGrant::for_test(100, Duration::from_millis(100));
        let progress =
            gate::advance_workspace_root_removal(&mut next, &mut grant, 0, &mut |_, _| {
                panic!("root should not complete before the lease/rmdir grant seam")
            })
            .unwrap();
        if retired.exists() && !retired.join("lease.lock").exists() {
            assert_eq!(progress, gate::WorkspaceRemovalProgress::Pending);
            observed_gap = true;
            break;
        }
    }
    assert!(
        observed_gap,
        "did not reach actual cooperative lease-removal seam"
    );
    let recovered = store.recover_for_read().unwrap();
    assert_eq!(recovered.recovery.publishing_recovered, 1);
    assert!(recovered.janitor.first_issue.is_none(), "{recovered:?}");
    assert!(retired.exists());
    assert!(
        !retired.join("lease.lock").exists(),
        "recovery recreated a removed lease inode"
    );
    assert!(
        sibling.exists(),
        "required read recovery removed retained sibling payload"
    );
    let mut complete = false;
    for _ in 0..8 {
        let mut next = gate::prepare_pending_workspace_root_removal(&domain, &memory)
            .unwrap()
            .unwrap();
        let existed = retired.exists();
        let mut grant = MutationGrant::for_test(100, Duration::from_millis(100));
        let progress =
            gate::advance_workspace_root_removal(&mut next, &mut grant, 0, &mut |outcome, _| {
                match outcome {
                    gate::WorkspaceRootOutcome::Removed(_) => assert!(existed),
                    gate::WorkspaceRootOutcome::RecoveredMissing(_) => assert!(!existed),
                }
                assert!(!retired.exists());
                Ok(())
            })
            .unwrap();
        if progress == gate::WorkspaceRemovalProgress::Complete {
            complete = true;
            break;
        }
    }
    assert!(complete);
    assert!(!retired.exists());
    assert!(
        gate::prepare_pending_workspace_root_removal(&domain, &memory)
            .unwrap()
            .is_none()
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn managed_read_recovery_closes_registered_run_without_replaying() {
    use crate::storage::maintenance::collection::budget::CleanupMemory;
    for promoted in [false, true] {
        let (root, store) = store(if promoted {
            "read-published"
        } else {
            "read-staged"
        });
        let session = prepared(&store);
        let id = session.candidate.generation_id.clone();
        let run = leave_publishing(&store, session, promoted);
        assert!(
            run.join(".workspace.binding").is_file(),
            "fixture must have genuine producer registration"
        );
        let domain = crate::storage::maintenance::lifecycle::ownership::ReferenceDomain::managed(
            store.layout(),
        )
        .unwrap();
        let memory = CleanupMemory::new(8 * 1024 * 1024).unwrap();
        assert!(
            crate::storage::maintenance::lifecycle::controls::prepare_terminal_workspace_boxed(
                &run, &domain, &memory
            )
            .is_err()
        );
        let recovered = store.recover_for_read().unwrap();
        assert_eq!(recovered.recovery.publishing_recovered, 1);
        assert!(recovered.janitor.first_issue.is_none(), "{recovered:?}");
        assert!(
            run.exists(),
            "read recovery traversed/removed retained payload"
        );
        assert_eq!(
            store
                .read_active_generation()
                .unwrap()
                .unwrap()
                .generation_id,
            id
        );
        let terminal =
            crate::storage::maintenance::lifecycle::controls::prepare_terminal_workspace_boxed(
                &run, &domain, &memory,
            )
            .unwrap();
        drop(terminal);
        let pointer = fs::read(store.layout.active_pointer_path()).unwrap();
        let repeated = store.recover_for_read().unwrap();
        assert_eq!(
            repeated.recovery.publishing_recovered, 0,
            "owner-terminal recovered publication replayed on next read"
        );
        assert_eq!(
            fs::read(store.layout.active_pointer_path()).unwrap(),
            pointer
        );
        fs::remove_dir_all(root).unwrap();
    }
}

#[test]
fn managed_read_recovery_preserves_a_newer_active_generation() {
    let (root, store) = store("stale-published-run");
    let stale = prepared(&store);
    let stale_paths = store
        .layout
        .generation(&stale.candidate.generation_id)
        .unwrap();
    let run = leave_publishing(&store, stale, true);

    let mut newer = prepared(&store);
    let published = newer
        .publish_with_stats_typed(&GraphSummary::default())
        .unwrap();
    newer.finish_without_cleanup();
    let pointer = fs::read(store.layout.active_pointer_path()).unwrap();

    let recovered = store.recover_for_read().unwrap();
    assert_eq!(recovered.recovery.publishing_recovered, 1);
    assert!(recovered.janitor.first_issue.is_none(), "{recovered:?}");
    assert!(stale_paths.root().is_dir());
    assert!(!stale_paths.retired_path().exists());
    let journal: RunJournal =
        serde_json::from_slice(&fs::read(run.join("journal.json")).unwrap()).unwrap();
    assert_eq!(journal.phase, RunPhase::Failed);
    assert_eq!(journal.active_generation_id, Some(published.generation_id));
    assert_eq!(
        store
            .recover_for_read()
            .unwrap()
            .recovery
            .publishing_recovered,
        0
    );
    assert_eq!(
        fs::read(store.layout.active_pointer_path()).unwrap(),
        pointer
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn managed_typed_recovery_accepts_staged_only_and_published_only_seams() {
    for promoted in [false, true] {
        let (root, store) = store(if promoted { "published" } else { "staged" });
        let session = prepared(&store);
        let id = session.candidate.generation_id.clone();
        let run = leave_publishing(&store, session, promoted);
        let result = store.cleanup_typed().unwrap();
        assert_eq!(result.recovery.publishing_recovered, 1);
        assert!(result.recovery.observation_complete);
        assert!(result.janitor.first_issue.is_none());
        assert_eq!(
            store
                .read_active_generation()
                .unwrap()
                .unwrap()
                .generation_id,
            id
        );
        assert!(!run.exists());
        fs::remove_dir_all(root).unwrap();
    }
}

#[test]
fn managed_typed_ambiguous_pointer_error_retains_bytes_and_requires_durability_recovery() {
    let (root, store) = store("ambiguous");
    let mut session = prepared(&store);
    let id = session.candidate.generation_id.clone();
    let run = session.workspace_root().to_path_buf();
    let fault = inject_managed_fault(ManagedFault::PointerAfterRename);
    let error = session
        .publish_with_stats_typed(&GraphSummary::default())
        .unwrap_err();
    assert!(error.to_string().contains("after rename"));
    drop(fault);
    drop(session);
    let generation = store.layout.generation(&id).unwrap();
    assert!(
        !generation.retired_path().exists(),
        "uncertain pointer failure marked candidate retired"
    );
    let evidence = || {
        [
            fs::read(run.join("journal.json")).unwrap(),
            fs::read(store.layout.active_pointer_path()).unwrap(),
            fs::read(generation.metadata_path()).unwrap(),
            fs::read(generation.ready_path()).unwrap(),
        ]
    };
    let before = evidence();
    assert!(
        try_open_locked(store.layout.writer_lock_path(), LockMode::Exclusive)
            .unwrap()
            .is_some()
    );
    let fault = inject_scoped_managed_sync_fault(store.layout.storage_root()).unwrap();
    assert!(store
        .cleanup_typed()
        .unwrap_err()
        .to_string()
        .contains("mandatory managed sync"));
    assert_eq!(evidence(), before);
    drop(fault);
    let result = store.cleanup_typed().unwrap();
    assert_eq!(result.recovery.publishing_recovered, 1);
    assert_eq!(
        fs::read(store.layout.active_pointer_path()).unwrap(),
        before[1]
    );
    assert_eq!(fs::read(generation.metadata_path()).unwrap(), before[2]);
    assert_eq!(fs::read(generation.ready_path()).unwrap(), before[3]);
    assert!(!run.exists());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn managed_typed_required_corrupt_or_missing_evidence_is_not_an_absent_alternative() {
    for corrupt_present in [false, true] {
        let (root, store) = store(if corrupt_present {
            "corrupt"
        } else {
            "missing"
        });
        let session = prepared(&store);
        let staged = session.candidate.paths.root().to_path_buf();
        let published = store
            .layout
            .generation(&session.candidate.generation_id)
            .unwrap();
        let run = leave_publishing(&store, session, false);
        if corrupt_present {
            fs::create_dir_all(published.root()).unwrap();
            fs::write(published.db_path(), b"invalid present evidence").unwrap();
        } else {
            fs::remove_dir_all(&staged).unwrap();
        }
        let journal = fs::read(run.join("journal.json")).unwrap();
        assert!(store.cleanup_typed().is_err());
        assert_eq!(fs::read(run.join("journal.json")).unwrap(), journal);
        if corrupt_present {
            assert!(
                staged.exists(),
                "silently preferred/replaced staged alternative"
            );
        }
        fs::remove_dir_all(root).unwrap();
    }
}

#[test]
fn managed_typed_generation_issue_never_preempts_required_replay_or_its_error() {
    for corrupt_run in [false, true] {
        let (root, store) = store(if corrupt_run {
            "later-error"
        } else {
            "later-success"
        });
        let session = prepared(&store);
        let id = session.candidate.generation_id.clone();
        let run = leave_publishing(&store, session, false);
        if corrupt_run {
            let mut journal: RunJournal =
                serde_json::from_slice(&fs::read(run.join("journal.json")).unwrap()).unwrap();
            journal.candidate_generation_id = Some("../invalid".into());
            write_json_atomically(&run.join("journal.json"), &journal).unwrap();
        }
        let fault = inject_managed_fault(ManagedFault::GenerationScan);
        if corrupt_run {
            let error = store.cleanup_typed().unwrap_err().to_string();
            assert!(
                error.starts_with("invalid managed generation id"),
                "{error}"
            );
            assert!(
                error.contains("cleanup failed: injected generation-only"),
                "{error}"
            );
        } else {
            let result = store.cleanup_typed().unwrap();
            assert_eq!(result.recovery.publishing_recovered, 1);
            assert!(result.recovery.observation_complete);
            assert!(result.janitor.first_issue.is_some());
            assert_eq!(
                store
                    .read_active_generation()
                    .unwrap()
                    .unwrap()
                    .generation_id,
                id
            );
            assert!(run.exists(), "first optional issue should defer disposal");
            assert_eq!(result.janitor.legacy.run_recovery.skipped_locked, 1);
        }
        drop(fault);
        fs::remove_dir_all(root).unwrap();
    }
}

#[test]
fn managed_typed_recovered_publication_retains_run_until_persisted_barrier_resolves() {
    let (root, store) = store("persisted-barrier");
    let session = prepared(&store);
    let id = session.candidate.generation_id.clone();
    let run = leave_publishing(&store, session, false);
    fs::write(run.join("cleanup-barrier.json"), b"invalid cleanup barrier").unwrap();
    let journal = fs::read(run.join("journal.json")).unwrap();
    let report = store.cleanup_typed().unwrap();
    assert_eq!(report.recovery.publishing_recovered, 1);
    assert!(report.recovery.observation_complete);
    assert!(report.janitor.pending);
    assert_eq!(report.janitor.legacy.run_recovery.skipped_locked, 1);
    assert!(report
        .janitor
        .first_issue
        .as_ref()
        .unwrap()
        .source
        .to_string()
        .contains("invalid run cleanup barrier"));
    assert_eq!(
        store
            .read_active_generation()
            .unwrap()
            .unwrap()
            .generation_id,
        id
    );
    assert_eq!(fs::read(run.join("journal.json")).unwrap(), journal);
    // Strict compatibility still returns the original optional source and
    // never bypasses the persisted containment gate on its next attempt.
    assert!(store
        .cleanup()
        .unwrap_err()
        .to_string()
        .contains("invalid run cleanup barrier"));
    assert!(run.exists());
    fs::remove_file(run.join("cleanup-barrier.json")).unwrap();
    store.cleanup().unwrap();
    assert!(!run.exists());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn managed_typed_merge_preserves_first_issue_with_a_complete_latest_report() {
    // Pure report algebra: this synthetic complete observation makes no
    // filesystem-disposal claim. Actual removal is tested by bounded GC.
    let mut first = ManagedJanitorReport::complete();
    first.issue(
        ManagedJanitorStage::PublishedRunJournal,
        NativeError::InvalidInput("first journal diagnostic".into()),
        true,
    );
    first.legacy.run_recovery.skipped_locked = 1;
    let mut latest = ManagedJanitorReport::complete();
    latest.issue(
        ManagedJanitorStage::TerminalRunRemoval,
        NativeError::InvalidInput("second diagnostic".into()),
        false,
    );
    first.merge_latest(latest);
    assert_eq!(first.issue_count, 2);
    assert!(!first.pending);
    assert_eq!(first.legacy.run_recovery.skipped_locked, 0);
    assert_eq!(
        first.first_issue.as_ref().unwrap().source.to_string(),
        "first journal diagnostic"
    );
    assert_eq!(
        first.into_legacy().unwrap_err().to_string(),
        "first journal diagnostic"
    );
}

#[test]
fn managed_registered_owner_finish_retains_terminal_work_for_bounded_collection() {
    let (root, store) = store("terminal-retention");
    let mut session = prepared(&store);
    // Strict recovery may report the genuinely live owner without deleting
    // its workspace or turning that pending state into a primary error.
    assert_eq!(
        session
            .recover_and_gc()
            .unwrap()
            .run_recovery
            .skipped_locked,
        1
    );
    let candidate = session.candidate_db_path();
    let bytes = fs::read(&candidate).unwrap();
    let workspace = session.take_workspace().unwrap();
    let run = workspace.root().to_path_buf();
    workspace.finish().unwrap();
    assert!(run.exists());
    assert_eq!(fs::read(&candidate).unwrap(), bytes);
    session.finish_without_cleanup();
    let domain =
        crate::storage::maintenance::lifecycle::ownership::ReferenceDomain::managed(store.layout())
            .unwrap();
    let memory =
        crate::storage::maintenance::collection::budget::CleanupMemory::new(8 * 1024 * 1024)
            .unwrap();
    crate::storage::maintenance::lifecycle::controls::prepare_terminal_workspace_boxed(
        &run, &domain, &memory,
    )
    .unwrap();
    let latest = store.recover_for_read().unwrap();
    assert!(
        latest.janitor.pending,
        "terminal retention was reported disposed"
    );
    assert_eq!(latest.janitor.legacy.run_recovery.skipped_locked, 0);
    assert!(latest.janitor.first_issue.is_none());
    assert!(run.exists());
    assert_eq!(fs::read(candidate).unwrap(), bytes);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn managed_snapshot_confirmation_defers_until_interrupted_publication_replays() {
    let (root, store) = store("snapshot-pending-publisher");
    let mut first = prepared(&store);
    first
        .publish_with_stats_typed(&GraphSummary::default())
        .unwrap();
    first.finish_without_cleanup();
    let snapshot = store.open_read().unwrap();
    let second = prepared(&store);
    let next = second.candidate.generation_id.clone();
    leave_publishing(&store, second, false);
    let reader = store.open_state_lock(LockMode::Shared).unwrap();
    assert_eq!(
        store.recover_for_read().unwrap().janitor.deferred_reason,
        Some("managed_state_busy")
    );
    let confirmation = store.confirm_unchanged(&snapshot);
    drop(reader);
    assert!(confirmation.unwrap_err().contains("managed_state_busy"));
    assert!(!store.confirm_unchanged(&snapshot).unwrap());
    assert_eq!(store.open_read().unwrap().generation_id, next);
    drop(snapshot);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn managed_refresh_admission_replays_before_selecting_the_base() {
    let (root, store) = store("refresh-replay-admission");
    let interrupted = prepared(&store);
    let next = interrupted.candidate.generation_id.clone();
    leave_publishing(&store, interrupted, false);
    let admitted = store.begin_refresh().unwrap();
    assert_eq!(
        admitted.base_generation.as_ref().unwrap().generation_id,
        next
    );
    drop(admitted);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn managed_snapshot_confirmation_preserves_unscoped_legacy_runs() {
    let (root, store) = store("legacy-unscoped-confirmation");
    let mut first = prepared(&store);
    first
        .publish_with_stats_typed(&GraphSummary::default())
        .unwrap();
    first.finish_without_cleanup();
    let legacy = store.layout.runs_root().join("run-old");
    fs::create_dir(&legacy).unwrap();
    fs::write(legacy.join("lease.lock"), b"").unwrap();
    let snapshot = store.open_read().unwrap();
    assert!(snapshot.published_at_ms > 0);
    assert!(store.confirm_unchanged(&snapshot).unwrap());
    drop(store.begin_refresh().unwrap());
    assert!(legacy.join("lease.lock").exists());
    drop(snapshot);
    fs::remove_dir_all(root).unwrap();
}
