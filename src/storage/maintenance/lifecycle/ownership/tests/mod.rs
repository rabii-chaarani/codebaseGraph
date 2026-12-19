#[cfg(target_os = "linux")]
use super::reference_adapter::resources_overlap;
use super::reference_adapter::{claim_maintenance_with_owned, MaintenanceLease};
use super::*;
use crate::storage::atomic::write_json_atomically;
use crate::storage::inventory::{default_direct, DirectPair, MaintenanceTarget};
use crate::storage::locks::try_open_existing_locked;
use crate::storage::locks::{open_locked, path_identity, LockMode, WriterLease};
use std::fs;
use std::path::{Path, PathBuf};

mod canonical_epoch;
mod direct_lock;

use crate::storage::containment::BuildDescriptorV2;
use crate::storage::direct::DirectStore;
use crate::storage::managed::ManagedStore;
use canonical_epoch::with_canonical_epoch_advance;
use sha2::{Digest, Sha256};
use std::fs::OpenOptions;
use std::io::Write;
use std::sync::Arc;
use std::time::{Duration, Instant};

struct Fixture {
    root: PathBuf,
    target: MaintenanceTarget,
    layout: ManagedLayout,
}
impl Fixture {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!(
            "cleanup-s2-{}",
            crate::storage::layout::generation::managed_generation_id()
        ));
        fs::create_dir(&root).unwrap();
        let root = fs::canonicalize(root).unwrap();
        let state = root.join(".codebaseGraph");
        fs::create_dir(&state).unwrap();
        let layout = ManagedLayout::new(state.join("storage"));
        layout.ensure_roots().unwrap();
        fs::write(state.join("config.json"), br#"{"schema_version":2}"#).unwrap();
        for path in [layout.writer_lock_path(), layout.state_lock_path()] {
            drop(open_locked(path, LockMode::Exclusive).unwrap());
        }
        let target = MaintenanceTarget {
            repository_root: root.clone(),
            state_root: state,
            storage_root: None,
            direct_pair: None,
            config_path: None,
        };
        Self {
            root,
            target,
            layout,
        }
    }
    fn direct(&self) -> (MaintenanceTarget, DirectLayout) {
        let pair = default_direct(&self.target);
        let layout = DirectLayout::new(&pair.database, &pair.manifest);
        fs::write(&pair.database, b"db").unwrap();
        fs::write(&pair.manifest, br#"{"files":{}}"#).unwrap();
        drop(ArtifactUseLease::acquire_shared(&layout.artifact_root_path()).unwrap());
        let mut target = self.target.clone();
        target.direct_pair = Some(pair);
        (target, layout)
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}
fn acquired(admission: MaintenanceAdmission<'_>) -> MaintenanceLease<'_> {
    match admission {
        MaintenanceAdmission::Acquired(lease) => lease,
        other => panic!("expected acquired: {other:?}"),
    }
}

fn tracked_domain(fixture: &Fixture, name: &str) -> (ManagedLayout, ReferenceDomain) {
    let layout = ManagedLayout::new(fixture.root.join(name));
    let fresh = crate::storage::layout::create_fresh_reference_root(layout.storage_root())
        .unwrap()
        .unwrap();
    layout.ensure_roots().unwrap();
    let writer = open_locked(layout.writer_lock_path(), LockMode::Exclusive).unwrap();
    let domain = ReferenceDomain::managed(&layout).unwrap();
    assert!(initialize_fresh_reference_domain(&domain, &fresh, &writer).unwrap());
    drop(writer);
    (layout, domain)
}
fn observed(domain: &ReferenceDomain) -> ReferenceEpoch {
    match observe_reference_epoch(domain).unwrap() {
        EpochObservation::Verified(epoch) => epoch,
        other => panic!("expected verified epoch: {other:?}"),
    }
}

#[test]
fn dc_workspace_root_removal_restarts_after_partial_effects_and_failed_done() {
    use crate::storage::run_workspace::RunWorkspace;
    use {
        crate::storage::maintenance::collection::budget::CleanupMemory,
        crate::storage::maintenance::collection::budget::MutationGrant,
    };
    use {
        crate::storage::maintenance::lifecycle::controls as control,
        crate::storage::maintenance::lifecycle::workspace_gate as removal,
    };
    let fixture = Fixture::new();
    let (layout, domain) = tracked_domain(&fixture, "root-removal-restart");
    let run = RunWorkspace::create_scoped(layout.runs_root(), &domain, None).unwrap();
    let root = run.retire_for_maintenance().unwrap();
    // This unit isolates root-final transport after receipt collection. All
    // these files were produced by this fixture; production drains them via
    // the origin candidate/journal path, exercised by controller tests.
    for entry in fs::read_dir(root.join(".workspace-origins")).unwrap() {
        fs::remove_file(entry.unwrap().path()).unwrap();
    }
    let memory = CleanupMemory::new(8 * 1024 * 1024).unwrap();
    let mut terminal = control::prepare_terminal_workspace(&root, &domain, &memory).unwrap();
    let mut initial =
        removal::prepare_workspace_root_removal(&root, &domain, Some(&terminal), &memory).unwrap();
    let mut grant = MutationGrant::for_test(100, Duration::from_secs(2));
    assert_eq!(
        removal::begin_workspace_root_removal(&mut terminal, &mut initial, &mut grant).unwrap(),
        removal::WorkspaceRemovalProgress::Pending
    );
    drop(initial);
    drop(terminal);
    let mut saw_actual_removal = false;
    let mut failed_done = false;
    for _ in 0..16 {
        let mut next = removal::prepare_pending_workspace_root_removal(&domain, &memory)
            .unwrap()
            .expect("durable exact removing intent");
        let mut grant = MutationGrant::for_test(100, Duration::from_secs(2));
        let root_existed_before = root.exists();
        let result =
            removal::advance_workspace_root_removal(&mut next, &mut grant, 0, &mut |outcome, _| {
                match outcome {
                    removal::WorkspaceRootOutcome::Removed(_) => assert!(
                        root_existed_before,
                        "actual-rmdir token fabricated after a prior invocation"
                    ),
                    removal::WorkspaceRootOutcome::RecoveredMissing(_) => assert!(
                        !root_existed_before,
                        "missing-root recovery claimed while root was present"
                    ),
                }
                assert!(!root.exists());
                failed_done = true;
                Err(crate::storage::locks::FixedControlProblem::InvalidRecord.into())
            });
        // Actual namespace removal and delivery of its durable Done event
        // can occupy different grants. Observe the former independently.
        saw_actual_removal |= root_existed_before && !root.exists();
        if failed_done {
            assert!(result.is_err());
            break;
        }
        assert_eq!(result.unwrap(), removal::WorkspaceRemovalProgress::Pending);
    }
    assert!(saw_actual_removal);
    assert!(
        failed_done,
        "first legitimate completion callback was not exercised"
    );
    assert!(!root.exists());
    // Failed durable completion keeps Removing. Recovery cannot invent the
    // prior invocation's actual-rmdir event; it reports RecoveredMissing.
    let mut pending = removal::prepare_pending_workspace_root_removal(&domain, &memory)
        .unwrap()
        .unwrap();
    let mut called = false;
    let mut grant = MutationGrant::for_test(100, Duration::from_secs(2));
    assert_eq!(
        removal::advance_workspace_root_removal(&mut pending, &mut grant, 0, &mut |outcome, _| {
            assert!(matches!(
                outcome,
                removal::WorkspaceRootOutcome::RecoveredMissing(_)
            ));
            called = true;
            Ok(())
        })
        .unwrap(),
        removal::WorkspaceRemovalProgress::Complete
    );
    assert!(called);
    assert!(
        removal::prepare_pending_workspace_root_removal(&domain, &memory)
            .unwrap()
            .is_none()
    );
}

#[test]
fn dc_workspace_root_removal_unknown_sibling_never_starts_intent() {
    use crate::storage::maintenance::collection::budget::CleanupMemory;
    use crate::storage::run_workspace::RunWorkspace;
    use {
        crate::storage::maintenance::lifecycle::controls as control,
        crate::storage::maintenance::lifecycle::workspace_gate as removal,
    };
    let fixture = Fixture::new();
    let (layout, domain) = tracked_domain(&fixture, "root-removal-unknown");
    let run = RunWorkspace::create_scoped(layout.runs_root(), &domain, None).unwrap();
    let root = run.retire_for_maintenance().unwrap();
    for entry in fs::read_dir(root.join(".workspace-origins")).unwrap() {
        fs::remove_file(entry.unwrap().path()).unwrap();
    }
    let memory = CleanupMemory::new(8 * 1024 * 1024).unwrap();
    let terminal = control::prepare_terminal_workspace(&root, &domain, &memory).unwrap();
    fs::write(root.join("foreign-owned"), b"preserve").unwrap();
    assert!(
        removal::prepare_workspace_root_removal(&root, &domain, Some(&terminal), &memory).is_err()
    );
    assert_eq!(fs::read(root.join("foreign-owned")).unwrap(), b"preserve");
    assert!(
        removal::prepare_pending_workspace_root_removal(&domain, &memory)
            .unwrap()
            .is_none()
    );
}

#[test]
fn dc_s2_workspace_terminal_admission_preserves_local_source_with_unrelated_producer() {
    use crate::storage::maintenance::lifecycle::controls as control;
    use crate::storage::run_workspace::RunWorkspace;
    use {
        crate::storage::maintenance::collection::budget::CleanupMemory,
        crate::storage::maintenance::collection::budget::MutationGrant,
    };
    let fixture = Fixture::new();
    let (layout, domain) = tracked_domain(&fixture, "terminal-source");
    let run = RunWorkspace::create_scoped(layout.runs_root(), &domain, None).unwrap();
    let mut output =
        control::WorkspaceOutputFile::create_new(&run.staging_root().join("owned.csv"))
            .unwrap()
            .expect("genuine registered output");
    output.write_all(b"a,b\n1,2\n").unwrap();
    let completed = output.finish().unwrap();
    assert_eq!(completed.len(), 8);
    assert_eq!(
        completed.digest(),
        <[u8; 32]>::from(Sha256::digest(b"a,b\n1,2\n"))
    );
    drop(completed);
    let root = run.retire_for_maintenance().unwrap();
    assert!(root.exists());
    let memory = CleanupMemory::new(8 * 1024 * 1024).unwrap();
    let mut prepared = control::prepare_terminal_workspace(&root, &domain, &memory).unwrap();
    let source = prepared.source_epoch();
    let unrelated = ReferenceMutation::begin_in_domain(&domain).unwrap();
    let mut called = false;
    let mut grant = MutationGrant::for_test(100, Duration::from_secs(2));
    let advance =
        control::with_terminal_workspace(&mut prepared, &mut grant, 0, &mut |lease, _| {
            assert_eq!(lease.source_epoch(), source);
            assert_eq!(lease.root_identity(), path_identity(&root).unwrap());
            called = true;
            Ok(())
        })
        .unwrap();
    assert!(called);
    assert_eq!(advance.after, advance.before + 1);
    assert_eq!(prepared.source_epoch(), source);
    drop(unrelated);
    assert_eq!(observed(&domain).counter(), advance.after);
}

#[test]
fn dc_workspace_terminal_apply_refuses_reappeared_barrier() {
    use crate::storage::maintenance::lifecycle::controls as control;
    use crate::storage::run_workspace::RunWorkspace;
    use {
        crate::storage::maintenance::collection::budget::CleanupMemory,
        crate::storage::maintenance::collection::budget::MutationGrant,
    };

    let fixture = Fixture::new();
    let (layout, domain) = tracked_domain(&fixture, "terminal-barrier");
    let barrier = fixture.root.join("retired-registry");
    let mut run = RunWorkspace::create_scoped(layout.runs_root(), &domain, None).unwrap();
    run.set_cleanup_barrier(barrier.clone()).unwrap();
    let root = run.retire_for_maintenance().unwrap();
    let memory = CleanupMemory::new(8 * 1024 * 1024).unwrap();
    let mut prepared = control::prepare_terminal_workspace(&root, &domain, &memory).unwrap();
    let epoch = observed(&domain);

    fs::create_dir(&barrier).unwrap();
    let mut grant = MutationGrant::for_test(100, Duration::from_secs(2));
    let result = control::with_terminal_workspace(&mut prepared, &mut grant, 0, &mut |_, _| {
        panic!("terminal effect ran after the pinned absence changed");
    });
    assert!(result.is_err());
    assert_eq!(observed(&domain).counter(), epoch.counter());

    fs::remove_dir(&barrier).unwrap();
    let mut grant = MutationGrant::for_test(100, Duration::from_secs(2));
    let advance =
        control::with_terminal_workspace(&mut prepared, &mut grant, 0, &mut |_, _| Ok(())).unwrap();
    assert_eq!(advance.before, epoch.counter());
    assert_eq!(observed(&domain).counter(), advance.after);
}

#[test]
fn dc_s2_workspace_live_output_prevents_terminal_and_preserves_root() {
    use crate::storage::maintenance::lifecycle::controls::WorkspaceOutputFile;
    use crate::storage::run_workspace::RunWorkspace;
    let fixture = Fixture::new();
    let (layout, domain) = tracked_domain(&fixture, "terminal-live-output");
    let run = RunWorkspace::create_scoped(layout.runs_root(), &domain, None).unwrap();
    let root = run.root().to_owned();
    let output = WorkspaceOutputFile::create_new(&run.staging_root().join("live.csv"))
        .unwrap()
        .unwrap();
    assert!(run.retire_for_maintenance().is_err());
    assert!(root.exists());
    drop(output);
    assert!(root.exists());
}

#[test]
fn dc_s2_workspace_child_owns_startup_gate_and_late_start_refuses_closed() {
    use crate::storage::maintenance::lifecycle::controls::WorkspaceStartupBinding;
    use crate::storage::run_workspace::RunWorkspace;
    let fixture = Fixture::new();
    let (layout, domain) = tracked_domain(&fixture, "terminal-child-startup");
    let run = RunWorkspace::create_scoped(layout.runs_root(), &domain, None).unwrap();
    let binding = WorkspaceStartupBinding::discover(run.root())
        .unwrap()
        .unwrap();
    let child = binding.acquire().unwrap();
    child.recheck_building().unwrap();
    drop(child);
    let root = run.retire_for_maintenance().unwrap();
    assert!(binding.acquire().is_err());
    assert!(root.exists());
}

#[test]
fn dc_s2_producer_capability_borrows_live_tracked_root_and_activity() {
    let fixture = Fixture::new();
    let (_layout, domain) = tracked_domain(&fixture, "producer-capability");
    let mutation = ReferenceMutation::begin_in_domain(&domain).unwrap();
    let capability = mutation
        .artifact_root_producer_capability()
        .unwrap()
        .unwrap();
    assert_eq!(capability.root(), domain.artifact_root());
    assert_eq!(
        capability.root_identity(),
        directory_identity(domain.artifact_root()).unwrap()
    );
    assert_eq!(
        capability.coordination_identity(),
        path_identity(&domain.artifact_root().join(".use.lock")).unwrap()
    );
    assert_eq!(
        capability.incarnation(),
        mutation.activity.producer_binding.unwrap().incarnation
    );
    assert!(capability.revalidate().unwrap());
    assert!(try_open_existing_locked(
        &domain.artifact_root().join(".use.lock"),
        LockMode::Exclusive
    )
    .unwrap()
    .is_none());
    assert!(matches!(
        observe_reference_epoch(&domain).unwrap(),
        EpochObservation::Pending(_)
    ));
    trait AmbiguousIfSend<A> {
        fn check() {}
    }
    impl<T: ?Sized> AmbiguousIfSend<()> for T {}
    impl<T: ?Sized + Send> AmbiguousIfSend<u8> for T {}
    let _ = <ArtifactRootProducerCapability<'_> as AmbiguousIfSend<_>>::check;
    trait AmbiguousIfSync<A> {
        fn check() {}
    }
    impl<T: ?Sized> AmbiguousIfSync<()> for T {}
    impl<T: ?Sized + Sync> AmbiguousIfSync<u8> for T {}
    let _ = <ArtifactRootProducerCapability<'_> as AmbiguousIfSync<_>>::check;
    trait AmbiguousIfClone<A> {
        fn check() {}
    }
    impl<T: ?Sized> AmbiguousIfClone<()> for T {}
    impl<T: Clone> AmbiguousIfClone<u8> for T {}
    let _ = <ArtifactRootProducerCapability<'_> as AmbiguousIfClone<_>>::check;
    // Consume this non-owning proof before releasing or checking its lender.
    #[allow(clippy::drop_non_drop)]
    drop(capability);
    // Capability drop cannot release its lender's actual ownership.
    assert!(try_open_existing_locked(
        &domain.artifact_root().join(".use.lock"),
        LockMode::Exclusive
    )
    .unwrap()
    .is_none());
    drop(mutation);
    assert!(try_open_existing_locked(
        &domain.artifact_root().join(".use.lock"),
        LockMode::Exclusive
    )
    .unwrap()
    .is_some());
    assert!(matches!(
        observe_reference_epoch(&domain).unwrap(),
        EpochObservation::Verified(_)
    ));
}

#[test]
fn dc_s2_optional_producer_capability_never_repairs_untracked_or_corrupt_proof() {
    let fixture = Fixture::new();
    let untracked = ReferenceMutation::begin_producing(&fixture.layout.artifacts_root()).unwrap();
    assert!(untracked
        .artifact_root_producer_capability()
        .unwrap()
        .is_none());
    fs::write(
        fixture.layout.artifacts_root().join("primary-data"),
        b"primary work remains allowed",
    )
    .unwrap();
    drop(untracked);
    let (_layout, domain) = tracked_domain(&fixture, "corrupt-producer-capability");
    let mutation = ReferenceMutation::begin_in_domain(&domain).unwrap();
    let path = domain.artifact_root().join(".use-cohort.json");
    let capability = mutation
        .artifact_root_producer_capability()
        .unwrap()
        .unwrap();
    let original = fs::read(&path).unwrap();
    for bytes in [b"invalid".to_vec(), vec![b' '; 1025]] {
        fs::write(&path, &bytes).unwrap();
        assert!(!capability.revalidate().unwrap());
        assert!(mutation
            .artifact_root_producer_capability()
            .unwrap()
            .is_none());
        fs::write(
            domain.artifact_root().join("primary-data"),
            b"optional attestation is absent",
        )
        .unwrap();
        assert_eq!(fs::read(&path).unwrap(), bytes);
    }
    fs::write(&path, original).unwrap();
    assert!(capability.revalidate().unwrap());
}

#[test]
fn dc_s2_producer_capability_uses_actual_borrowed_exclusive_root() {
    let fixture = Fixture::new();
    let (layout, _domain) = tracked_domain(&fixture, "borrowed-producer-capability");
    write_json_atomically(
        &fixture.target.state_root.join("config.json"),
        &serde_json::json!({
            "schema_version": 2, "repo_root": fixture.root, "storage_root": layout.storage_root()
        }),
    )
    .unwrap();
    let mut target = fixture.target.clone();
    target.storage_root = Some(layout.storage_root().to_owned());
    let lease = acquired(claim_maintenance(&target).unwrap());
    let mutation = lease.begin_reference_mutation().unwrap();
    assert!(mutation._root_use.is_none());
    let capability = mutation
        .artifact_root_producer_capability()
        .unwrap()
        .unwrap();
    assert_eq!(capability.root_use.mode(), LockMode::Exclusive);
    assert!(capability.revalidate().unwrap());
    // Consume this non-owning proof before releasing or checking its lender.
    #[allow(clippy::drop_non_drop)]
    drop(capability);
    drop(mutation);
    // Borrowed mutation/capability never releases caller-owned root guard.
    assert!(
        try_open_existing_locked(&layout.artifacts_root().join(".use.lock"), LockMode::Shared)
            .unwrap()
            .is_none()
    );
    lease.artifact.revalidate().unwrap();
    drop(lease);
    assert!(
        try_open_existing_locked(&layout.artifacts_root().join(".use.lock"), LockMode::Shared)
            .unwrap()
            .is_some()
    );
}

#[test]
fn dc_s2_factory_creates_bound_fixed_names_before_tracked_producer_use() {
    use {
        crate::storage::maintenance::lifecycle::controls,
        crate::storage::maintenance::lifecycle::controls::PublisherBinding,
    };
    let fixture = Fixture::new();
    let (layout, domain) = tracked_domain(&fixture, "bound-publisher-factory");
    let root = layout.artifacts_root();
    let binding_path = root.join(".publication.binding");
    let mutation = ReferenceMutation::begin_in_domain(&domain).unwrap();
    let mut capability = mutation
        .artifact_root_producer_capability()
        .unwrap()
        .unwrap();
    // This is the positive native activation qualification. Optional
    // unsupported-filesystem fallback is tested separately and cannot make
    // this test pass without a durable, actually usable publisher binding.
    assert!(
        binding_path.is_file(),
        "factory activation requires durable native namespace flushing on this fixture filesystem"
    );
    let bytes = fs::read(&binding_path).unwrap();
    let binding = PublisherBinding::decode(&bytes).unwrap();
    assert_eq!(binding.root, capability.root_identity());
    assert_eq!(binding.coordination, capability.coordination_identity());
    assert_eq!(binding.incarnation, capability.incarnation());
    assert_eq!(
        binding.stream,
        Some(path_identity(&root.join(".publication.stream")).unwrap())
    );
    assert!(fs::read(root.join(".publication.stream"))
        .unwrap()
        .is_empty());
    let mut publication = controls::try_begin_root_publication(&mut capability)
        .unwrap()
        .unwrap();
    assert_eq!(publication.directory().identity(), binding.root);
    assert_eq!(publication.root(), root);
    assert_eq!(
        publication.root_cohort_identity(),
        path_identity(&root.join(".use-cohort.json")).unwrap()
    );
    assert_eq!(
        publication.publication_binding_identity(),
        path_identity(&binding_path).unwrap()
    );
    assert_eq!(publication.binding(), &binding);
    assert_eq!(publication.committed().generation, 0);
    assert!(publication.revalidate_existing().unwrap());
    let mut update = controls::PrimaryPublicationScratch::new();
    let next = publication
        .publish_primary_control(b"producer creation intent", &mut update)
        .unwrap();
    assert_eq!(next.generation, 1);
    assert!(publication.revalidate_existing().unwrap());
    let mut committed = [0; controls::PAYLOAD_BYTES];
    let len = publication.read_primary_control(&mut committed).unwrap();
    assert_eq!(&committed[..len], b"producer creation intent");
    assert!(
        try_open_existing_locked(&root.join(".publication.selector"), LockMode::Exclusive)
            .unwrap()
            .is_none()
    );
    drop(publication);
    assert!(
        try_open_existing_locked(&root.join(".publication.selector"), LockMode::Exclusive)
            .unwrap()
            .is_some()
    );
    let reopened = controls::try_begin_root_publication(&mut capability)
        .unwrap()
        .unwrap();
    assert_eq!(reopened.committed().generation, 1);
    drop(reopened);
    // Namespace lease drop cannot release the caller's root/activity guards.
    assert!(ArtifactUseLease::try_exclusive(&root).unwrap().is_none());
    // Consume this non-owning proof before releasing or checking its lender.
    #[allow(clippy::drop_non_drop)]
    drop(capability);
    drop(mutation);
    assert!(ArtifactUseLease::try_exclusive(&root).unwrap().is_some());
}

#[test]
fn dc_s2_factory_partial_names_are_never_repaired_or_retried_on_acquisition() {
    use {
        crate::storage::maintenance::lifecycle::controls::initialize_publication_controls,
        crate::storage::maintenance::lifecycle::controls::PublicationFactoryScratch,
    };
    let fixture = Fixture::new();
    let root = fixture.root.join("partial-factory");
    fs::create_dir(&root).unwrap();
    let lock = open_locked(root.join(".use.lock"), LockMode::Exclusive).unwrap();
    let mut incarnation = [0; 32];
    getrandom::fill(&mut incarnation).unwrap();
    lock.initialize_creation_incarnation(incarnation).unwrap();
    let anchor =
        crate::storage::locks::RootedDirectory::open(&root, directory_identity(&root).unwrap())
            .unwrap();
    fs::write(
        root.join(".publication.data1"),
        b"unknown preexisting control",
    )
    .unwrap();
    let fresh = FreshPublicationRoot {
        anchor: &anchor,
        root_use: &lock,
        incarnation,
    };
    let mut scratch = PublicationFactoryScratch::new();
    assert!(initialize_publication_controls(&fresh, &mut scratch).is_err());
    assert!(!root.join(".publication.binding").exists());
    let first_id = path_identity(&root.join(".publication.data0")).unwrap();
    assert!(initialize_publication_controls(&fresh, &mut scratch).is_err());
    assert_eq!(
        path_identity(&root.join(".publication.data0")).unwrap(),
        first_id
    );
    assert_eq!(
        fs::read(root.join(".publication.data1")).unwrap(),
        b"unknown preexisting control"
    );
    drop(lock);
    let producer = ReferenceMutation::begin_producing(&root).unwrap();
    assert!(producer
        .artifact_root_producer_capability()
        .unwrap()
        .is_none());
    fs::write(root.join("primary-data"), b"primary work remains possible").unwrap();
    assert!(!root.join(".publication.binding").exists());
    assert!(!root.join(".use-cohort.json").exists());
}

#[test]
fn dc_s2_cache_consumer_is_existing_readonly_and_does_not_advance_or_decode_optional_proof() {
    let fixture = Fixture::new();
    let (layout, domain) = tracked_domain(&fixture, "read-only-cache-consumer");
    let root = layout.artifacts_root();
    fs::write(root.join("partition.json"), b"validated cached data").unwrap();
    let before_epoch = fs::read(root.join(REFERENCE_EPOCH_FILE)).unwrap();
    let cohort_path = root.join(".use-cohort.json");
    let before_cohort = fs::read(&cohort_path).unwrap();
    fs::write(&cohort_path, b"invalid optional cleanup proof").unwrap();
    let lock_path = root.join(".use.lock");
    let before_lock = fs::read(&lock_path).unwrap();
    let probe = OpenOptions::new()
        .read(true)
        .write(true)
        .open(&lock_path)
        .unwrap();
    struct RestorePermissions {
        path: PathBuf,
        permissions: fs::Permissions,
    }
    impl Drop for RestorePermissions {
        fn drop(&mut self) {
            let _ = fs::set_permissions(&self.path, self.permissions.clone());
        }
    }
    let original = fs::metadata(&lock_path).unwrap().permissions();
    let _restore = RestorePermissions {
        path: lock_path.clone(),
        permissions: original.clone(),
    };
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&lock_path, fs::Permissions::from_mode(0o444)).unwrap();
    }
    #[cfg(windows)]
    {
        let mut readonly = original.clone();
        readonly.set_readonly(true);
        fs::set_permissions(&lock_path, readonly).unwrap();
    }
    let reader = ArtifactUseLease::try_existing_shared_read(&root)
        .unwrap()
        .unwrap();
    assert!(reader.reference_activity.is_none());
    assert_eq!(
        fs::read(root.join("partition.json")).unwrap(),
        b"validated cached data"
    );
    assert_eq!(reader.lock.mode(), LockMode::Shared);
    // The probe's rights were granted BEFORE readonly permissions changed,
    // so this failure proves real lock exclusion rather than an ACL denial.
    assert!(fs2::FileExt::try_lock_exclusive(&probe).is_err());
    drop(reader);
    fs2::FileExt::try_lock_exclusive(&probe).unwrap();
    fs2::FileExt::unlock(&probe).unwrap();
    drop(probe);
    fs::set_permissions(&lock_path, original).unwrap();
    assert_eq!(fs::read(&lock_path).unwrap(), before_lock);
    assert_eq!(
        fs::read(root.join(REFERENCE_EPOCH_FILE)).unwrap(),
        before_epoch
    );
    assert_eq!(
        fs::read(&cohort_path).unwrap(),
        b"invalid optional cleanup proof"
    );
    fs::write(&cohort_path, before_cohort).unwrap();
    assert!(matches!(
        observe_reference_epoch(&domain).unwrap(),
        EpochObservation::Verified(_)
    ));
}

#[test]
fn dc_s2_cache_consumer_missing_guard_never_creates_or_attests_caller_owned_root() {
    let fixture = Fixture::new();
    let missing = fixture.root.join("missing-cache-root");
    assert!(ArtifactUseLease::try_existing_shared_read(&missing)
        .unwrap()
        .is_none());
    assert!(!missing.exists());
    let caller = fixture.root.join("caller-owned-cache");
    fs::create_dir(&caller).unwrap();
    fs::write(caller.join("payload"), b"caller data").unwrap();
    assert!(ArtifactUseLease::try_existing_shared_read(&caller)
        .unwrap()
        .is_none());
    assert_eq!(fs::read(caller.join("payload")).unwrap(), b"caller data");
    assert_eq!(fs::read_dir(&caller).unwrap().count(), 1);
    assert!(
        matches!(observe_artifact_cohort(&caller), Err(NativeError::Io(error)) if error.kind()==std::io::ErrorKind::NotFound)
    );
    assert!(!caller.join(".use.lock").exists());
    assert!(!caller.join(".use-cohort.json").exists());
}

#[test]
fn dc_epoch_initial_creator_excludes_fresh_coverage_until_effects_finish() {
    let fixture = Fixture::new();
    let layout = ManagedLayout::new(fixture.root.join("creator-domain"));
    let fresh = crate::storage::layout::create_fresh_reference_root(layout.storage_root())
        .unwrap()
        .unwrap();
    let producer = ReferenceMutation::begin_producing(&layout.artifacts_root()).unwrap();
    assert!(!producer.tracked());
    layout.ensure_roots().unwrap();
    let writer = open_locked(layout.writer_lock_path(), LockMode::Exclusive).unwrap();
    let domain = ReferenceDomain::managed(&layout).unwrap();
    assert!(!initialize_fresh_reference_domain(&domain, &fresh, &writer).unwrap());
    assert!(!domain.artifact_root().join(REFERENCE_EPOCH_FILE).exists());
    fs::write(
        domain.artifact_root().join("creator-effect"),
        b"before coverage",
    )
    .unwrap();
    drop(producer);
    assert!(initialize_fresh_reference_domain(&domain, &fresh, &writer).unwrap());
    drop(writer);
    assert_eq!(observed(&domain).counter(), 0);
}

#[test]
fn dc_epoch_new_cache_cannot_initialize_old_reference_domain() {
    let fixture = Fixture::new();
    assert!(
        crate::storage::layout::create_fresh_reference_root(fixture.layout.storage_root())
            .unwrap()
            .is_none()
    );
    let mutation = ReferenceMutation::begin_producing(&fixture.layout.artifacts_root()).unwrap();
    assert!(!mutation.tracked());
    drop(mutation);
    let domain = ReferenceDomain::managed(&fixture.layout).unwrap();
    assert!(matches!(
        observe_reference_epoch(&domain).unwrap(),
        EpochObservation::Pending(_)
    ));
    assert!(!domain.artifact_root().join(REFERENCE_EPOCH_FILE).exists());
}

#[test]
fn dc_epoch_automatic_direct_requires_fresh_idle_coverage() {
    let fixture = Fixture::new();
    let memory =
        crate::storage::maintenance::collection::budget::CleanupMemory::new(128 * 1024).unwrap();
    let (_, existing) = fixture.direct();
    drop(open_locked(existing.writer_lock_path(), LockMode::Exclusive).unwrap());
    assert!(
        prepare_automatic_direct(existing.db_path(), existing.manifest_path(), &memory)
            .unwrap()
            .is_none()
    );

    let fresh = fixture.root.join("automatic-direct-domain");
    let layout = DirectLayout::new(fresh.join("graph.ldb"), fresh.join("manifest.json"));
    let store = DirectStore::new(layout.clone()).unwrap();
    drop(store.begin_write().unwrap());
    assert!(
        prepare_automatic_direct(layout.db_path(), layout.manifest_path(), &memory)
            .unwrap()
            .is_some()
    );

    let domain = ReferenceDomain::direct(&layout).unwrap();
    let active = ReferenceMutation::begin_in_domain(&domain).unwrap();
    assert!(
        prepare_automatic_direct(layout.db_path(), layout.manifest_path(), &memory)
            .unwrap()
            .is_none()
    );
    drop(active);
    assert!(
        prepare_automatic_direct(layout.db_path(), layout.manifest_path(), &memory)
            .unwrap()
            .is_some()
    );
}

#[test]
fn dc_epoch_direct_recovery_invalidates_and_idle_read_does_not() {
    use crate::storage::direct::{DirectPublishJournal, DirectPublishPhase};
    let fixture = Fixture::new();
    let parent = fixture.root.join("fresh-direct-domain");
    let layout = DirectLayout::new(parent.join("graph.ldb"), parent.join("manifest.json"));
    let store = DirectStore::new(layout.clone()).unwrap();
    drop(store.begin_write().unwrap());
    let domain = ReferenceDomain::direct(&layout).unwrap();
    let old = observed(&domain);
    let mutation = ReferenceMutation::begin_in_domain(&domain).unwrap();
    fs::write(layout.db_candidate_path(), b"recovered database").unwrap();
    fs::write(layout.manifest_candidate_path(), b"{}").unwrap();
    let journal = DirectPublishJournal {
        phase: DirectPublishPhase::Prepared,
        db_path: layout.db_path().to_owned(),
        db_candidate_path: layout.db_candidate_path(),
        manifest_path: layout.manifest_path().to_owned(),
        manifest_candidate_path: layout.manifest_candidate_path(),
        db_sha256: format!("{:x}", Sha256::digest(b"recovered database")),
        manifest_sha256: format!("{:x}", Sha256::digest(b"{}")),
        sidecar_sha256: std::collections::BTreeMap::new(),
    };
    write_json_atomically(&layout.journal_path(), &journal).unwrap();
    drop(mutation);
    let before_recovery = observed(&domain);
    direct_lock::assert_admission(&store, &layout);
    assert_eq!(fs::read(layout.db_path()).unwrap(), b"recovered database");
    assert!(!layout.journal_path().exists());
    let after = observed(&domain);
    assert!(after.counter() > before_recovery.counter());
    assert_ne!(old, after);
    direct_lock::assert_admission(&store, &layout);
    assert_eq!(after, observed(&domain));
}

fn publish_tracked_generation(store: &ManagedStore, bytes: &[u8]) -> String {
    let mut session = store.begin_write().unwrap();
    fs::write(session.candidate_db_path(), bytes).unwrap();
    fs::write(session.candidate_manifest_path(), b"{}").unwrap();
    let id = session
        .publish_with_stats(&crate::protocol::GraphSummary {
            node_count: 0,
            edge_count: 0,
        })
        .unwrap();
    session.finish();
    id
}

#[test]
fn dc_epoch_managed_publication_reader_drop_and_generation_removal() {
    let fixture = Fixture::new();
    let (layout, domain) = tracked_domain(&fixture, "managed-publication-domain");
    let store = ManagedStore::new(layout.clone());
    let old = observed(&domain);
    let first = publish_tracked_generation(&store, b"first");
    let first_epoch = observed(&domain);
    assert!(first_epoch.counter() > old.counter());
    let reader = store.open_read().unwrap();
    assert_eq!(reader.generation_id, first);
    drop(reader);
    assert_eq!(
        first_epoch,
        observed(&domain),
        "active reader release is not a reference mutation"
    );
    let retained = store.open_read().unwrap();
    let second = publish_tracked_generation(&store, b"second");
    assert_ne!(first, second);
    assert!(layout.generation(&first).unwrap().root().exists());
    let before_removal = observed(&domain);
    drop(retained);
    assert!(layout.generation(&first).unwrap().root().exists());
    assert_eq!(observed(&domain), before_removal);
    store.cleanup().unwrap();
    assert!(!layout.generation(&first).unwrap().root().exists());
    assert!(observed(&domain).counter() > before_removal.counter());
}

#[test]
fn dc_epoch_managed_recovery_promotion_invalidates_before_references_change() {
    use crate::storage::run_workspace::{RunPhase, RunWorkspace};
    let fixture = Fixture::new();
    let (layout, domain) = tracked_domain(&fixture, "managed-recovery-domain");
    let store = ManagedStore::new(layout.clone());
    let base = publish_tracked_generation(&store, b"base");
    let run = RunWorkspace::create_scoped(layout.runs_root(), &domain, Some(base)).unwrap();
    let id = crate::storage::layout::generation::managed_generation_id();
    let generation = crate::storage::layout::generation::GenerationPaths::new(
        run.candidate_root().join(format!("gen-{id}")),
        &id,
    );
    generation.ensure_root().unwrap();
    fs::write(generation.db_path(), b"recovered").unwrap();
    fs::write(generation.manifest_path(), b"{}").unwrap();
    fs::write(generation.ready_path(), b"ready").unwrap();
    write_json_atomically(
        &generation.metadata_path(),
        &serde_json::json!({"schema_version":2,"generation_id":id}),
    )
    .unwrap();
    run.register_candidate(id.clone()).unwrap();
    run.mark_phase(RunPhase::Publishing, None, None).unwrap();
    let run_root = run.abandon_for_test();
    let before = observed(&domain);
    assert_eq!(
        store.cleanup().unwrap().run_recovery.publishing_recovered,
        1
    );
    assert_eq!(store.open_read().unwrap().generation_id, id);
    assert!(!run_root.exists());
    assert!(observed(&domain).counter() > before.counter());
}

#[test]
fn dc_epoch_retained_observation_does_not_block_current_writer_or_reader() {
    use std::sync::mpsc;
    let fixture = Fixture::new();
    let (layout, domain) = tracked_domain(&fixture, "parked-observation-domain");
    let store = ManagedStore::new(layout);
    let active = publish_tracked_generation(&store, b"readable");
    let (ready_tx, ready_rx) = mpsc::channel();
    let (resume_tx, resume_rx) = mpsc::channel();
    let background_domain = domain.clone();
    let background = std::thread::spawn(move || {
        let epoch = observed(&background_domain);
        ready_tx.send(()).unwrap();
        resume_rx.recv_timeout(Duration::from_secs(10)).unwrap();
        epoch
    });
    ready_rx.recv_timeout(Duration::from_secs(10)).unwrap();
    assert_eq!(store.open_read().unwrap().generation_id, active);
    let writer = store.begin_write().unwrap();
    writer.abort(None).unwrap();
    resume_tx.send(()).unwrap();
    assert_ne!(background.join().unwrap(), observed(&domain));
}

#[test]
fn dc_epoch_unassociated_old_orphan_is_preserved_without_repair() {
    let fixture = Fixture::new();
    let (layout, domain) = tracked_domain(&fixture, "legacy-orphan-domain");
    let orphan = layout.runs_root().join("run-legacy");
    fs::create_dir(&orphan).unwrap();
    fs::write(orphan.join("lease.lock"), b"").unwrap();
    fs::write(
        orphan.join("journal.json"),
        br#"{"run_id":"legacy","phase":"created"}"#,
    )
    .unwrap();
    let before = observed(&domain);
    let report =
        crate::storage::run_workspace::RunWorkspace::cleanup_orphans(layout.runs_root()).unwrap();
    assert_eq!(report.deleted, 0);
    assert_eq!(report.skipped_locked, 1);
    assert!(orphan.join("journal.json").is_file());
    assert!(!orphan.join(".reference-scope.json").exists());
    assert_eq!(before, observed(&domain));
}

#[test]
fn dc_epoch_observer_is_noncreating_and_does_not_advance() {
    let fixture = Fixture::new();
    let untracked = ReferenceDomain::managed(&fixture.layout).unwrap();
    let before = fs::read_dir(fixture.layout.artifacts_root())
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect::<Vec<_>>();
    assert!(matches!(
        observe_reference_epoch(&untracked).unwrap(),
        EpochObservation::Pending(_)
    ));
    let after = fs::read_dir(fixture.layout.artifacts_root())
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect::<Vec<_>>();
    assert_eq!(before, after);
    let (_, domain) = tracked_domain(&fixture, "observed-domain");
    let before = observed(&domain);
    assert_eq!(before.counter(), 0);
    assert_eq!(before, observed(&domain));
    assert_eq!(
        fs::metadata(domain.artifact_root().join(REFERENCE_EPOCH_FILE))
            .unwrap()
            .len(),
        REFERENCE_EPOCH_SIZE as u64
    );
}

#[test]
fn dc_epoch_activity_excludes_snapshots_until_all_producers_finish() {
    let fixture = Fixture::new();
    let (_, domain) = tracked_domain(&fixture, "active-domain");
    let old = observed(&domain);
    let first = ReferenceMutation::begin_in_domain(&domain).unwrap();
    assert!(first.tracked());
    let second = ArtifactUseLease::acquire_shared(domain.artifact_root())
        .unwrap()
        .into_lock();
    assert!(
        matches!(observe_reference_epoch(&domain).unwrap(), EpochObservation::Pending(reason) if reason == "reference_activity_in_use")
    );
    drop(first);
    assert!(matches!(
        observe_reference_epoch(&domain).unwrap(),
        EpochObservation::Pending(_)
    ));
    drop(second);
    let new = observed(&domain);
    assert_eq!(new.counter(), old.counter() + 2);
    assert_ne!(old, new);
}

#[test]
fn dc_epoch_crash_before_effect_invalidates_prior_snapshot() {
    const CHILD_ROOT: &str = "CODEBASE_GRAPH_EPOCH_CRASH_ROOT";
    if let Some(root) = std::env::var_os(CHILD_ROOT) {
        let _mutation = ReferenceMutation::begin_existing(Path::new(&root)).unwrap();
        assert!(_mutation.tracked());
        fs::write(
            Path::new(&root).join("child-entered"),
            b"durably invalidated",
        )
        .unwrap();
        // Deliberately skip Rust destructors to reproduce producer death.
        std::process::exit(0);
    }
    let fixture = Fixture::new();
    let (_, domain) = tracked_domain(&fixture, "crash-domain");
    let old = observed(&domain);
    let module = module_path!().split_once("::").unwrap().1;
    let test_name = format!("{module}::dc_epoch_crash_before_effect_invalidates_prior_snapshot");
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", &test_name, "--nocapture"])
        .env(CHILD_ROOT, domain.artifact_root())
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        domain.artifact_root().join("child-entered").is_file(),
        "child branch must actually execute"
    );
    assert!(!domain
        .artifact_root()
        .join("actual-artifact-effect")
        .exists());
    assert_eq!(observed(&domain).counter(), old.counter() + 1);
}

#[test]
fn dc_epoch_mismatched_producer_disables_existing_coverage_before_effects() {
    let fixture = Fixture::new();
    let (_, domain) = tracked_domain(&fixture, "mismatched-domain");
    let old = observed(&domain);
    let mut other = domain.clone();
    other.scope.address = [42; 32];
    let mutation = ReferenceMutation::begin_in_domain(&other).unwrap();
    assert!(!mutation.tracked());
    assert_eq!(mutation.pending_reason(), Some("reference_domain_mismatch"));
    fs::write(
        domain.artifact_root().join("uncovered-effect"),
        b"preserved",
    )
    .unwrap();
    drop(mutation);
    assert!(matches!(
        observe_reference_epoch(&domain).unwrap(),
        EpochObservation::Pending(_)
    ));
    assert_ne!(read_reference_epoch(domain.artifact_root()).unwrap(), old);
}

#[test]
fn dc_epoch_missing_or_unwritable_control_never_repairs_recognized_proof() {
    let fixture = Fixture::new();
    let (_, domain) = tracked_domain(&fixture, "missing-control-domain");
    let control = domain.artifact_root().join(".use.lock");
    fs::rename(&control, control.with_extension("old-use")).unwrap();
    assert!(ReferenceMutation::begin_in_domain(&domain).is_err());
    assert!(ArtifactUseLease::acquire_shared(domain.artifact_root()).is_err());
    assert!(!control.exists());
    assert!(!matches!(
        observe_reference_epoch(&domain),
        Ok(EpochObservation::Verified(_))
    ));
}

#[test]
fn dc_epoch_exhaustion_rejects_before_effects_and_releases_activity() {
    let fixture = Fixture::new();
    let (_, domain) = tracked_domain(&fixture, "exhausted-domain");
    let mut epoch = observed(&domain);
    epoch.record.counter = u64::MAX;
    let mut file = OpenOptions::new()
        .write(true)
        .open(domain.artifact_root().join(REFERENCE_EPOCH_FILE))
        .unwrap();
    file.write_all(&encode_reference_epoch(&epoch.record).unwrap())
        .unwrap();
    file.sync_all().unwrap();
    drop(file);
    let before = observed(&domain);
    let effect = domain.artifact_root().join("must-not-exist");
    let result = (|| -> Result<(), NativeError> {
        let _mutation = ReferenceMutation::begin_producing(domain.artifact_root())?;
        fs::write(&effect, b"effect")?;
        Ok(())
    })();
    assert!(result.is_err());
    assert!(!effect.exists());
    assert_eq!(observed(&domain), before);
}

#[test]
fn dc_epoch_scope_writer_replacement_stays_unknown() {
    let fixture = Fixture::new();
    let (layout, domain) = tracked_domain(&fixture, "writer-replaced-domain");
    let writer = layout.writer_lock_path();
    fs::rename(&writer, writer.with_extension("old-writer")).unwrap();
    drop(open_locked(&writer, LockMode::Exclusive).unwrap());
    assert!(matches!(
        observe_reference_epoch(&domain).unwrap(),
        EpochObservation::Pending(_)
    ));
    let current = ReferenceDomain::managed(&layout).unwrap();
    let mutation = ReferenceMutation::begin_in_domain(&current).unwrap();
    assert!(!mutation.tracked());
    drop(mutation);
    assert!(matches!(
        observe_reference_epoch(&current).unwrap(),
        EpochObservation::Pending(_)
    ));
}

#[test]
fn dc_epoch_scoped_run_lifetime_and_orphan_removal_invalidate() {
    use crate::storage::run_workspace::RunWorkspace;
    const CHILD_ROOT: &str = "CODEBASE_GRAPH_EPOCH_ORPHAN_ROOT";
    if let Some(root) = std::env::var_os(CHILD_ROOT) {
        let layout = ManagedLayout::new(PathBuf::from(root));
        let domain = ReferenceDomain::managed(&layout).unwrap();
        let run = RunWorkspace::create_scoped(layout.runs_root(), &domain, None).unwrap();
        write_json_atomically(&layout.storage_root().join("created-run.json"), &run.root())
            .unwrap();
        std::process::exit(0);
    }
    let fixture = Fixture::new();
    let (layout, domain) = tracked_domain(&fixture, "run-domain");
    let old = observed(&domain);
    let run = RunWorkspace::create_scoped(layout.runs_root(), &domain, None).unwrap();
    let path = run.root().to_owned();
    assert!(matches!(
        observe_reference_epoch(&domain).unwrap(),
        EpochObservation::Pending(_)
    ));
    run.finish().unwrap();
    assert!(
        path.exists(),
        "producer completion retains its terminal root for bounded collection"
    );
    assert!(observed(&domain).counter() > old.counter());
    assert_eq!(
        RunWorkspace::cleanup_orphans(layout.runs_root())
            .unwrap()
            .deleted,
        1
    );
    assert!(
        !path.exists(),
        "explicit strict compatibility cleanup still removes the terminal root"
    );
    let module = module_path!().split_once("::").unwrap().1;
    let test_name = format!("{module}::dc_epoch_scoped_run_lifetime_and_orphan_removal_invalidate");
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", &test_name, "--nocapture"])
        .env(CHILD_ROOT, layout.storage_root())
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let orphan: PathBuf =
        serde_json::from_slice(&fs::read(layout.storage_root().join("created-run.json")).unwrap())
            .unwrap();
    assert!(orphan.is_dir());
    let before_removal = observed(&domain);
    assert_eq!(
        RunWorkspace::cleanup_orphans(layout.runs_root())
            .unwrap()
            .deleted,
        1
    );
    assert!(!orphan.exists());
    assert!(observed(&domain).counter() > before_removal.counter());
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum EpochControlFault {
    Corrupt,
    Unwritable,
    Exhausted,
}

pub(crate) fn break_epoch_control(domain: &ReferenceDomain, fault: EpochControlFault) {
    let path = domain.artifact_root().join(REFERENCE_EPOCH_FILE);
    match fault {
        EpochControlFault::Corrupt => fs::write(path, b"interrupted epoch write").unwrap(),
        EpochControlFault::Unwritable => {
            let mut permissions = fs::metadata(&path).unwrap().permissions();
            permissions.set_readonly(true);
            fs::set_permissions(path, permissions).unwrap();
        }
        EpochControlFault::Exhausted => {
            let mut epoch = read_reference_epoch(domain.artifact_root()).unwrap();
            epoch.record.counter = u64::MAX;
            let mut file = OpenOptions::new().write(true).open(path).unwrap();
            file.write_all(&encode_reference_epoch(&epoch.record).unwrap())
                .unwrap();
            file.sync_all().unwrap();
        }
    }
}

#[test]
fn dc_epoch_optional_managed_cleanup_preserves_committed_read_and_residue() {
    for fault in [
        EpochControlFault::Corrupt,
        EpochControlFault::Unwritable,
        EpochControlFault::Exhausted,
    ] {
        let fixture = Fixture::new();
        let (layout, domain) = tracked_domain(&fixture, "optional-managed-domain");
        let store = ManagedStore::new(layout.clone());
        let old = publish_tracked_generation(&store, b"old committed graph");
        let retained = store.open_read().unwrap();
        let active = publish_tracked_generation(&store, b"current committed graph");
        let old_path = layout.generation(&old).unwrap().db_path();
        let old_identity = path_identity(&old_path).unwrap();
        let epoch_path = domain.artifact_root().join(REFERENCE_EPOCH_FILE);
        let permissions = fs::metadata(&epoch_path).unwrap().permissions();
        break_epoch_control(&domain, fault);
        let epoch_bytes = fs::read(&epoch_path).unwrap();
        let report = store.cleanup().unwrap();
        assert_eq!(report.retired_generations_pending, 1, "{fault:?}");
        assert_eq!(report.retired_generations_deleted, 0, "{fault:?}");
        assert_eq!(
            store.open_read().unwrap().generation_id,
            active,
            "{fault:?}"
        );
        assert_eq!(fs::read(&old_path).unwrap(), b"old committed graph");
        assert_eq!(path_identity(&old_path).unwrap(), old_identity);
        assert!(
            ReferenceMutation::begin_in_domain(&domain).is_err(),
            "producer must reject {fault:?}"
        );
        assert_eq!(fs::read(&epoch_path).unwrap(), epoch_bytes);
        drop(retained);
        assert_eq!(path_identity(&old_path).unwrap(), old_identity);
        fs::set_permissions(epoch_path, permissions).unwrap();
    }
}

#[test]
fn dc_epoch_optional_direct_cleanup_preserves_committed_read_but_not_journal_replay() {
    use crate::storage::direct::{DirectPublishJournal, DirectPublishPhase};
    for fault in [
        EpochControlFault::Corrupt,
        EpochControlFault::Unwritable,
        EpochControlFault::Exhausted,
    ] {
        let fixture = Fixture::new();
        let parent = fixture.root.join("optional-direct-domain");
        let layout = DirectLayout::new(parent.join("graph.ldb"), parent.join("manifest.json"));
        let store = DirectStore::new(layout.clone()).unwrap();
        let mut writer = store.begin_write().unwrap();
        fs::write(writer.db_candidate_path(), b"committed graph").unwrap();
        fs::write(writer.manifest_candidate_path(), b"{}").unwrap();
        writer.publish().unwrap();
        writer.finish();
        let domain = ReferenceDomain::direct(&layout).unwrap();
        let mutation = ReferenceMutation::begin_in_domain(&domain).unwrap();
        fs::write(layout.db_candidate_path(), b"unpublished residue").unwrap();
        fs::write(layout.manifest_candidate_path(), b"{}").unwrap();
        drop(mutation);
        let candidate_identity = path_identity(&layout.db_candidate_path()).unwrap();
        let database_identity = path_identity(layout.db_path()).unwrap();
        let epoch_path = domain.artifact_root().join(REFERENCE_EPOCH_FILE);
        let permissions = fs::metadata(&epoch_path).unwrap().permissions();
        break_epoch_control(&domain, fault);
        let epoch_bytes = fs::read(&epoch_path).unwrap();
        assert!(!layout.journal_path().exists());
        drop(store.begin_read().unwrap());
        assert!(store.candidate_cleanup_pending(), "{fault:?}");
        assert_eq!(
            path_identity(&layout.db_candidate_path()).unwrap(),
            candidate_identity
        );
        assert_eq!(
            fs::read(layout.db_candidate_path()).unwrap(),
            b"unpublished residue"
        );
        assert_eq!(path_identity(layout.db_path()).unwrap(), database_identity);
        assert_eq!(fs::read(layout.db_path()).unwrap(), b"committed graph");
        assert!(
            store.begin_write().is_err(),
            "producer must reject {fault:?}"
        );
        let journal = DirectPublishJournal {
            phase: DirectPublishPhase::Prepared,
            db_path: layout.db_path().to_owned(),
            db_candidate_path: layout.db_candidate_path(),
            manifest_path: layout.manifest_path().to_owned(),
            manifest_candidate_path: layout.manifest_candidate_path(),
            db_sha256: format!("{:x}", Sha256::digest(b"unpublished residue")),
            manifest_sha256: format!("{:x}", Sha256::digest(b"{}")),
            sidecar_sha256: std::collections::BTreeMap::new(),
        };
        write_json_atomically(&layout.journal_path(), &journal).unwrap();
        let journal_identity = path_identity(&layout.journal_path()).unwrap();
        assert!(
            store.begin_read().is_err(),
            "mandatory replay must reject {fault:?}"
        );
        assert_eq!(
            path_identity(&layout.journal_path()).unwrap(),
            journal_identity
        );
        assert_eq!(
            path_identity(&layout.db_candidate_path()).unwrap(),
            candidate_identity
        );
        assert_eq!(path_identity(layout.db_path()).unwrap(), database_identity);
        assert_eq!(
            fs::read(domain.artifact_root().join(REFERENCE_EPOCH_FILE)).unwrap(),
            epoch_bytes
        );
        fs::set_permissions(epoch_path, permissions).unwrap();
    }
}

#[test]
fn dc_epoch_collector_composes_owned_exclusive_root_without_reacquisition() {
    let fixture = Fixture::new();
    let lease = acquired(claim_maintenance(&fixture.target).unwrap());
    let mutation = lease.begin_reference_mutation().unwrap();
    assert!(!mutation.tracked());
    assert_eq!(mutation.pending_reason(), Some("reference_epoch_missing"));
    drop(mutation);
    drop(lease);
}

#[test]
fn dc_s2_family_replaced_parent_incarnation_invalidates_held_use() {
    let fixture = Fixture::new();
    let parent = fixture.root.join("replaceable-parent");
    fs::create_dir(&parent).unwrap();
    let database = parent.join("graph.ldb");
    let sentinel = parent.join("public-sentinel");
    fs::write(&sentinel, b"original public data").unwrap();
    let shared = DatabaseUseLease::acquire_shared(&database).unwrap();
    let detached = fixture.root.join("detached-parent");
    if let Err(error) = fs::rename(&parent, &detached) {
        #[cfg(windows)]
        if error.kind() == std::io::ErrorKind::PermissionDenied {
            // Windows can reject renaming a directory with open descendant
            // handles. Prove that this native prevention leaves the public
            // incarnation and actual family exclusion intact; do not skip.
            assert_eq!(directory_identity(&parent).unwrap(), shared.parent_identity);
            assert_eq!(fs::read(&sentinel).unwrap(), b"original public data");
            assert!(!database.exists());
            assert!(!detached.exists());
            shared.revalidate().unwrap();
            assert!(DatabaseUseLease::try_exclusive(&database)
                .unwrap()
                .is_none());
            let other = fixture.root.join("independent-parent");
            fs::create_dir(&other).unwrap();
            let independent = DatabaseUseLease::try_exclusive(&other.join("graph.ldb"))
                .unwrap()
                .unwrap();
            drop(independent);
            drop(shared);
            assert!(DatabaseUseLease::try_exclusive(&database)
                .unwrap()
                .is_some());
            return;
        }
        panic!("unexpected parent rename failure: {error}");
    }
    assert_eq!(
        fs::read(detached.join("public-sentinel")).unwrap(),
        b"original public data"
    );
    fs::create_dir(&parent).unwrap();
    fs::write(&database, b"fresh incarnation").unwrap();
    assert!(shared.revalidate().is_err());
    assert!(DatabaseUseLease::try_exclusive(&database)
        .unwrap()
        .is_some());
}

#[test]
fn dc_s2_family_group_deduplicates_same_parent_and_retains_all_guards() {
    let fixture = Fixture::new();
    let database = fixture.root.join("same-parent.ldb");
    let manifest = fixture.root.join("same-parent.json");
    fs::write(&database, b"db").unwrap();
    fs::write(&manifest, b"{}").unwrap();
    let mut group = DatabaseUseLease::try_exclusive_many(&[&database, &manifest])
        .unwrap()
        .unwrap();
    assert!(Arc::ptr_eq(&group[0].family, &group[1].family));
    let first = group[0].exclusive_proof().unwrap();
    let second = group[1].exclusive_proof().unwrap();
    assert_eq!(first.family_coordination, second.family_coordination);
    assert_ne!(first.coordination, second.coordination);
    // Dropping one resource cannot release its sibling's family authority.
    drop(group.remove(0));
    assert!(DatabaseUseLease::try_exclusive(&database)
        .unwrap()
        .is_none());
    drop(group);
    assert!(
        DatabaseUseLease::try_exclusive_many(&[&database, &manifest])
            .unwrap()
            .is_some()
    );
}

#[test]
fn dc_s2_family_group_handles_distinct_parents_and_duplicate_resource_keys() {
    let fixture = Fixture::new();
    let first = fixture.root.join("first");
    let second = fixture.root.join("second");
    fs::create_dir(&first).unwrap();
    fs::create_dir(&second).unwrap();
    let database = first.join("db.ldb");
    let manifest = second.join("manifest.json");
    fs::write(&database, b"db").unwrap();
    fs::write(&manifest, b"{}").unwrap();
    let group = DatabaseUseLease::try_exclusive_many(&[&database, &manifest, &database])
        .unwrap()
        .unwrap();
    assert!(Arc::ptr_eq(&group[0].family, &group[2].family));
    assert!(Arc::ptr_eq(&group[0].lock, &group[2].lock));
    assert!(!Arc::ptr_eq(&group[0].family, &group[1].family));
    assert_ne!(
        group[0].exclusive_proof().unwrap().family_coordination,
        group[1].exclusive_proof().unwrap().family_coordination
    );
}

#[test]
fn dc_s2_family_producer_conversion_holds_parent_until_session_release() {
    let fixture = Fixture::new();
    let database = fixture.root.join("producer.ldb");
    let unrelated = fixture.root.join("other-name.ldb");
    let shared = DatabaseUseLease::acquire_shared(&database).unwrap();
    let converted = shared.into_lock().unwrap();
    assert!(DatabaseUseLease::try_exclusive(&unrelated)
        .unwrap()
        .is_none());
    // Shared operations in the same family continue to coexist.
    drop(DatabaseUseLease::acquire_shared(&unrelated).unwrap());
    fs::write(&database, b"created while owned").unwrap();
    assert!(DatabaseUseLease::try_exclusive(&database)
        .unwrap()
        .is_none());
    drop(converted);
    assert!(DatabaseUseLease::try_exclusive(&database)
        .unwrap()
        .is_some());
}

#[test]
fn dc_s2_family_recreated_coordination_invalidates_destination_proof() {
    let fixture = Fixture::new();
    let (target, layout) = fixture.direct();
    let lease = acquired(claim_maintenance(&target).unwrap());
    let record = lease.cohort_record().unwrap();
    write_json_atomically(&lease.cohort_record_path(), &record).unwrap();
    assert!(lease.cohort_verified().unwrap());
    let family = layout
        .db_path()
        .parent()
        .unwrap()
        .join(".database-use-family.lock");
    drop(lease);
    fs::rename(&family, family.with_extension("previous-family")).unwrap();
    drop(open_locked(&family, LockMode::Shared).unwrap());
    let lease = acquired(claim_maintenance(&target).unwrap());
    assert!(!lease.cohort_verified().unwrap());
}

#[cfg(unix)]
#[test]
fn dc_s2_family_shared_existing_readable_coordination_requires_no_write_permission() {
    use std::os::unix::fs::PermissionsExt;
    let fixture = Fixture::new();
    let database = fixture.root.join("owned.ldb");
    let unrelated = fixture.root.join("other-user.ldb");
    drop(DatabaseUseLease::acquire_shared(&database).unwrap());
    let family = fixture.root.join(".database-use-family.lock");
    fs::set_permissions(&family, fs::Permissions::from_mode(0o444)).unwrap();
    let shared = DatabaseUseLease::acquire_shared(&unrelated).unwrap();
    assert_eq!(shared.family.mode(), LockMode::Shared);
    drop(shared);
    fs::set_permissions(family, fs::Permissions::from_mode(0o600)).unwrap();
}

#[cfg(windows)]
#[test]
fn dc_s2_family_windows_shared_readonly_coordination_requires_no_write_permission() {
    let fixture = Fixture::new();
    let database = fixture.root.join("owned.ldb");
    let unrelated = fixture.root.join("other-user.ldb");
    drop(DatabaseUseLease::acquire_shared(&database).unwrap());
    let family = fixture.root.join(".database-use-family.lock");
    let mut permissions = fs::metadata(&family).unwrap().permissions();
    permissions.set_readonly(true);
    fs::set_permissions(&family, permissions).unwrap();
    let result = DatabaseUseLease::acquire_shared(&unrelated);
    let mut permissions = fs::metadata(&family).unwrap().permissions();
    permissions.set_readonly(false);
    fs::set_permissions(&family, permissions).unwrap();
    assert!(result.is_ok());
}

#[cfg(target_os = "macos")]
#[test]
fn dc_s2_family_macos_unicode_nfc_nfd_existing_and_creation_aliases_exclude() {
    let fixture = Fixture::new();
    let database = fixture.root.join("caf\u{e9}.ldb");
    let alias = fixture.root.join("cafe\u{301}.ldb");
    // Guard the absent resource through creation under another spelling.
    let shared = DatabaseUseLease::acquire_shared(&alias).unwrap();
    assert!(DatabaseUseLease::try_exclusive(&database)
        .unwrap()
        .is_none());
    fs::write(&database, b"database").unwrap();
    assert_eq!(
        path_identity(&database).unwrap(),
        path_identity(&alias).unwrap()
    );
    assert_eq!(
        crate::storage::locks::file_link_count(&fs::File::open(&alias).unwrap()).unwrap(),
        1
    );
    assert!(DatabaseUseLease::try_exclusive(&database)
        .unwrap()
        .is_none());
    drop(shared);
    let shared = DatabaseUseLease::acquire_shared(&database).unwrap();
    assert!(DatabaseUseLease::try_exclusive(&alias).unwrap().is_none());
    drop(shared);
    assert!(DatabaseUseLease::try_exclusive(&alias).unwrap().is_some());
}

#[cfg(target_os = "macos")]
#[test]
fn dc_s2_family_macos_long_s_consumer_blocks_ascii_direct_even_with_valid_record() {
    let fixture = Fixture::new();
    let (target, layout) = fixture.direct();
    let lease = acquired(claim_maintenance(&target).unwrap());
    write_json_atomically(&lease.cohort_record_path(), &lease.cohort_record().unwrap()).unwrap();
    assert!(lease.cohort_verified().unwrap());
    drop(lease);
    let name = layout.db_path().file_name().unwrap().to_str().unwrap();
    assert!(name.contains('s'));
    let alias = layout
        .db_path()
        .with_file_name(name.replacen('s', "\u{17f}", 1));
    assert_eq!(
        path_identity(&alias).unwrap(),
        path_identity(layout.db_path()).unwrap()
    );
    let shared = DatabaseUseLease::acquire_shared(&alias).unwrap();
    assert!(DatabaseUseLease::try_exclusive(layout.db_path())
        .unwrap()
        .is_none());
    assert!(
        matches!(claim_maintenance(&target).unwrap(), MaintenanceAdmission::Deferred(reason) if reason == "database_parent_in_use")
    );
    drop(shared);
    assert!(acquired(claim_maintenance(&target).unwrap())
        .cohort_verified()
        .unwrap());
}

#[cfg(target_os = "macos")]
#[test]
fn dc_s2_family_macos_parent_aliases_deduplicate_physical_family() {
    let fixture = Fixture::new();
    let parent = fixture.root.join("caf\u{e9}");
    let alias = fixture.root.join("cafe\u{301}");
    fs::create_dir(&parent).unwrap();
    let database = parent.join("db.ldb");
    let manifest = alias.join("manifest.json");
    fs::write(&database, b"db").unwrap();
    fs::write(&manifest, b"{}").unwrap();
    assert_eq!(
        path_identity(&parent).unwrap(),
        path_identity(&alias).unwrap()
    );
    let group = DatabaseUseLease::try_exclusive_many(&[&database, &manifest])
        .unwrap()
        .unwrap();
    assert!(Arc::ptr_eq(&group[0].family, &group[1].family));
}

#[test]
fn dc_s2_review_managed_read_resolution_completes_with_paused_collector() {
    use std::sync::mpsc;
    let fixture = Fixture::new();
    let generation = fixture.layout.generation("readable").unwrap();
    generation.ensure_root().unwrap();
    fs::write(generation.db_path(), b"committed database fixture").unwrap();
    fs::write(generation.manifest_path(), br#"{"files":{}}"#).unwrap();
    fs::write(generation.ready_path(), b"").unwrap();
    write_json_atomically(
        &generation.metadata_path(),
        &serde_json::json!({"schema_version":2,"generation_id":"readable"}),
    )
    .unwrap();
    write_json_atomically(
        &fixture.layout.active_pointer_path(),
        &serde_json::json!({"schema_version":2,"generation_id":"readable"}),
    )
    .unwrap();
    let collector = acquired(claim_maintenance(&fixture.target).unwrap());
    let store = ManagedStore::new(fixture.layout.clone());
    let (tx, rx) = mpsc::channel();
    let reader = std::thread::spawn(move || {
        let result = store
            .cleanup()
            .and_then(|_| store.resolve_active_read())
            .map(|snapshot| snapshot.map(|snapshot| snapshot.generation_id));
        tx.send(result).unwrap();
    });
    assert_eq!(
        rx.recv_timeout(Duration::from_secs(2))
            .expect("reader must finish while collector remains paused")
            .unwrap(),
        Some("readable".into())
    );
    assert!(collector.artifact_cohort_verified().unwrap());
    drop(collector);
    reader.join().unwrap();
}

#[cfg(unix)]
#[test]
fn dc_s2_review_dangling_worker_state_is_unknown_and_preserved() {
    use std::os::unix::fs::symlink;
    let fixture = Fixture::new();
    let state = fixture.layout.worker_state_path();
    symlink(fixture.root.join("missing-worker-evidence"), &state).unwrap();
    assert!(
        matches!(claim_maintenance(&fixture.target).unwrap(), MaintenanceAdmission::Unknown(reason) if reason == "worker_state_identity_unknown")
    );
    assert!(fs::symlink_metadata(state)
        .unwrap()
        .file_type()
        .is_symlink());
}

#[cfg(unix)]
#[test]
fn dc_s2_review_unreadable_worker_state_is_unknown_and_preserved() {
    use std::os::unix::fs::PermissionsExt;
    let fixture = Fixture::new();
    let state = fixture.layout.worker_state_path();
    fs::write(&state, b"unreadable or invalid containment evidence").unwrap();
    fs::set_permissions(&state, fs::Permissions::from_mode(0o0)).unwrap();
    let observed = claim_maintenance(&fixture.target).unwrap();
    fs::set_permissions(&state, fs::Permissions::from_mode(0o600)).unwrap();
    assert!(
        matches!(observed, MaintenanceAdmission::Unknown(reason) if reason == "worker_state_unreadable" || reason == "worker_state_identity_unknown")
    );
    assert_eq!(
        fs::read(state).unwrap(),
        b"unreadable or invalid containment evidence"
    );
}

#[cfg(windows)]
#[test]
fn dc_s2_review_unreadable_windows_worker_state_is_unknown_and_preserved() {
    use std::os::windows::fs::OpenOptionsExt;
    let fixture = Fixture::new();
    let state = fixture.layout.worker_state_path();
    fs::write(&state, b"unavailable containment evidence").unwrap();
    let exclusive = OpenOptions::new()
        .read(true)
        .share_mode(0)
        .open(&state)
        .unwrap();
    assert!(matches!(
        claim_maintenance(&fixture.target).unwrap(),
        MaintenanceAdmission::Unknown(_)
    ));
    drop(exclusive);
    assert!(state.is_file());
}

#[test]
fn dc_s2_review_legacy_database_new_cache_requires_destination_migration_proof() {
    let fixture = Fixture::new();
    let (target, layout) = fixture.direct();
    // The legacy database existed before this cache was created.
    let lease = acquired(claim_maintenance(&target).unwrap());
    assert!(lease.artifact_cohort_verified().unwrap());
    assert!(!lease.cohort_verified().unwrap());
    let record = lease.cohort_record().unwrap();
    assert_eq!(record.resource_use.len(), 2);
    let path = lease.cohort_record_path();
    write_json_atomically(&path, &record).unwrap();
    assert!(lease.cohort_verified().unwrap());
    drop(lease);
    // A recreated use-lock inode invalidates otherwise identical file proof.
    let (_, use_path) = database_lock_path(layout.db_path(), false).unwrap();
    fs::rename(&use_path, use_path.with_extension("old-use-lock")).unwrap();
    drop(open_locked(&use_path, LockMode::Shared).unwrap());
    let lease = acquired(claim_maintenance(&target).unwrap());
    assert!(!lease.cohort_verified().unwrap());
    write_json_atomically(&path, &lease.cohort_record().unwrap()).unwrap();
    assert!(lease.cohort_verified().unwrap());
    drop(lease);
    let old = fixture.target.state_root.join("old-database-incarnation");
    fs::rename(layout.db_path(), old).unwrap();
    fs::write(layout.db_path(), b"new database incarnation").unwrap();
    let lease = acquired(claim_maintenance(&target).unwrap());
    assert!(!lease.cohort_verified().unwrap());
}

#[test]
fn dc_s2_review_publication_proof_does_not_bless_legacy_destination_or_sibling() {
    let fixture = Fixture::new();
    let collector = acquired(claim_maintenance(&fixture.target).unwrap());
    let mut use_leases = Vec::new();
    for id in ["fresh", "legacy"] {
        let generation = fixture.layout.generation(id).unwrap();
        generation.ensure_root().unwrap();
        fs::write(generation.db_path(), id).unwrap();
        fs::write(generation.manifest_path(), br#"{"files":{}}"#).unwrap();
        let group = DatabaseUseLease::try_exclusive_many(&[
            &generation.db_path(),
            &generation.manifest_path(),
        ])
        .unwrap()
        .unwrap();
        let mut group = group.into_iter();
        use_leases.push((group.next().unwrap(), group.next().unwrap()));
    }
    let (fresh_db, fresh_manifest) = &use_leases[0];
    let publication = collector
        .publication_cohort_record(fresh_db, fresh_manifest)
        .unwrap();
    assert!(collector
        .publication_cohort_verified(&publication, fresh_db, fresh_manifest)
        .unwrap());
    let (legacy_db, legacy_manifest) = &use_leases[1];
    assert!(!collector
        .publication_cohort_verified(&publication, legacy_db, legacy_manifest)
        .unwrap());
    write_json_atomically(&collector.cohort_record_path(), &publication).unwrap();
    assert!(!collector.cohort_verified().unwrap());
    assert_eq!(
        serde_json::to_value(publication).unwrap()["origin"],
        "guarded_publication"
    );
    assert_eq!(
        serde_json::to_value(collector.cohort_record().unwrap()).unwrap()["origin"],
        "controlled_migration"
    );
    drop(collector);
    drop(use_leases);
    let (target, _) = fixture.direct();
    let direct = acquired(claim_maintenance(&target).unwrap());
    let publication = direct.direct_publication_cohort_record().unwrap();
    assert!(direct
        .direct_publication_cohort_verified(&publication)
        .unwrap());
    write_json_atomically(&direct.cohort_record_path(), &publication).unwrap();
    assert!(!direct.cohort_verified().unwrap());
}

#[test]
fn dc_s2_publication_nonce_proof_is_optional_but_never_numeric_only() {
    for mode in ["untracked", "corrupt", "recycled", "tracked"] {
        let fixture = Fixture::new();
        let (target, layout) = fixture.direct();
        let lease = acquired(claim_maintenance(&target).unwrap());
        let record = lease.direct_publication_cohort_record().unwrap();
        assert!(lease.direct_publication_cohort_verified(&record).unwrap());
        let mut legacy = record.clone();
        legacy.version = 1;
        assert!(!lease.direct_publication_cohort_verified(&legacy).unwrap());
        let mut missing = record.clone();
        missing.artifact_incarnation = None;
        assert!(!lease.direct_publication_cohort_verified(&missing).unwrap());
        let root = lease.artifact.root.clone();
        drop(lease);
        let path = root.join(".use.lock");
        let bytes = match mode {
            "untracked" => Vec::new(),
            "corrupt" => {
                let mut bytes = fs::read(&path).unwrap();
                bytes[9] ^= 1;
                bytes
            }
            "recycled" => {
                let mut nonce = record.artifact_incarnation.unwrap();
                nonce[0] ^= 1;
                crate::storage::locks::encode_coordination_incarnation(nonce).to_vec()
            }
            _ => fs::read(&path).unwrap(),
        };
        fs::write(&path, &bytes).unwrap();
        // Same numeric inode and primary files remain usable: an optional
        // cleanup proof cannot introduce a mandatory publication failure.
        assert_eq!(path_identity(&path).unwrap(), record.artifact_coordination);
        let lease = acquired(claim_maintenance(&target).unwrap());
        let informational = lease.direct_publication_cohort_record().unwrap();
        assert_eq!(
            lease.direct_publication_cohort_verified(&record).unwrap(),
            mode == "tracked"
        );
        assert_eq!(
            lease
                .direct_publication_cohort_verified(&informational)
                .unwrap(),
            mode == "tracked"
        );
        if matches!(mode, "untracked" | "corrupt") {
            assert!(informational.artifact_incarnation.is_none());
            assert!(!lease
                .direct_publication_cohort_verified(&informational)
                .unwrap());
        }
        drop(lease);
        assert_eq!(fs::read(&path).unwrap(), bytes);
        assert!(layout.db_path().is_file());
        assert!(layout.manifest_path().is_file());
    }
}

#[cfg(target_os = "linux")]
#[test]
fn dc_s2_review_linux_case_only_distinct_registrations_remain_distinct() {
    let fixture = Fixture::new();
    let (target, layout) = fixture.direct();
    let upper = layout.db_path().with_file_name(
        layout
            .db_path()
            .file_name()
            .unwrap()
            .to_string_lossy()
            .to_uppercase(),
    );
    fs::write(&upper, b"distinct case-sensitive database").unwrap();
    assert_ne!(
        path_identity(&upper).unwrap(),
        path_identity(layout.db_path()).unwrap()
    );
    let other_manifest = fixture.target.state_root.join("other-manifest.json");
    fs::write(&other_manifest, b"{}").unwrap();
    register_direct_pair(&DirectLayout::new(&upper, &other_manifest)).unwrap();
    assert!(!resources_overlap(&upper, layout.db_path()));
    assert!(matches!(
        claim_maintenance(&target).unwrap(),
        MaintenanceAdmission::Acquired(_)
    ));
}

#[cfg(any(unix, windows))]
#[test]
fn dc_s2_review_hardlinked_coordination_invalidates_held_authority() {
    let fixture = Fixture::new();
    let path = fixture.layout.writer_lock_path();
    let writer = open_locked(&path, LockMode::Exclusive).unwrap();
    let alias = fixture.root.join("held-writer-alias.lock");
    fs::hard_link(&path, &alias).unwrap();
    assert!(!writer.verifies(&path, LockMode::Exclusive).unwrap());
    assert!(try_open_existing_locked(&alias, LockMode::Exclusive).is_err());
}

#[cfg(windows)]
#[test]
fn dc_s2_review_windows_case_alias_shares_resource_coordination() {
    let fixture = Fixture::new();
    let database = fixture.root.join("CaseOnly.ldb");
    let alias = fixture.root.join("caseonly.LDB");
    fs::write(&database, b"database").unwrap();
    assert_eq!(
        path_identity(&database).unwrap(),
        path_identity(&alias).unwrap()
    );
    let shared = DatabaseUseLease::acquire_shared(&database).unwrap();
    assert!(DatabaseUseLease::try_exclusive(&alias).unwrap().is_none());
    drop(shared);
    assert!(DatabaseUseLease::try_exclusive(&alias).unwrap().is_some());
}

#[cfg(windows)]
#[test]
fn dc_s2_review_windows_resource_and_coordination_hardlinks_are_rejected() {
    let fixture = Fixture::new();
    let database = fixture.root.join("native-windows.ldb");
    fs::write(&database, b"database").unwrap();
    let alias = fixture.root.join("native-windows-alias.ldb");
    fs::hard_link(&database, &alias).unwrap();
    assert!(DatabaseUseLease::acquire_shared(&database).is_err());
    assert!(DatabaseUseLease::try_exclusive(&alias).is_err());
    let writer_path = fixture.layout.writer_lock_path();
    let writer = open_locked(&writer_path, LockMode::Exclusive).unwrap();
    let lock_alias = fixture.root.join("writer-alias.lock");
    fs::hard_link(&writer_path, &lock_alias).unwrap();
    assert!(!writer.verifies(&writer_path, LockMode::Exclusive).unwrap());
    assert!(try_open_existing_locked(&lock_alias, LockMode::Exclusive).is_err());
}

#[test]
fn dc_s2_shared_manifest_registration_across_database_parents_is_retained() {
    let fixture = Fixture::new();
    let (target, layout) = fixture.direct();
    let other_parent = fixture.root.join("other-db-parent");
    fs::create_dir(&other_parent).unwrap();
    let alternate = DirectLayout::new(other_parent.join("other.ldb"), layout.manifest_path());
    register_direct_pair(&alternate).unwrap();
    assert!(
        matches!(claim_maintenance(&target).unwrap(), MaintenanceAdmission::Unknown(r) if r == "direct_registered_pair_overlap")
    );
}

#[test]
fn dc_s2_external_bound_managed_store_does_not_require_local_state() {
    let fixture = Fixture::new();
    let external = ManagedLayout::new(fixture.root.join("external-storage"));
    external.ensure_roots().unwrap();
    drop(open_locked(external.writer_lock_path(), LockMode::Exclusive).unwrap());
    let config_path = fixture.root.join("external-config.json");
    write_json_atomically(&config_path, &serde_json::json!({"schema_version":2, "repo_root": fixture.root, "storage_root":external.storage_root()})).unwrap();
    fs::remove_dir_all(&fixture.target.state_root).unwrap();
    let mut target = fixture.target.clone();
    target.config_path = Some(config_path);
    target.storage_root = Some(external.storage_root().to_owned());
    let lease = acquired(claim_maintenance(&target).unwrap());
    assert!(lease.artifact_cohort_verified().unwrap());
    assert!(!fixture.target.state_root.exists());
}

#[test]
fn dc_s2_current_v2_receipt_and_unknown_v1_follow_existing_guardian_policy() {
    use crate::storage::containment::{ContainmentProof, ExitOutcome};
    let fixture = Fixture::new();
    let lifecycle = fixture
        .layout
        .phase_workspace_root()
        .join("phase-1/.lifecycle-complete");
    fs::create_dir_all(&lifecycle).unwrap();
    drop(open_locked(lifecycle.join("lease"), LockMode::Exclusive).unwrap());
    let descriptor = BuildDescriptorV2 {
        version: 2,
        build_id: "a".repeat(64),
        lifecycle_dir: lifecycle.clone(),
        endpoint: "unused".into(),
        nonce: "unused".into(),
        worker_pid: std::process::id(),
        guardian_pid: std::process::id(),
        proof: ContainmentProof::Pending,
    };
    write_json_atomically(&lifecycle.join("proof.json"), &descriptor).unwrap();
    assert!(
        matches!(claim_maintenance(&fixture.target).unwrap(), MaintenanceAdmission::Unknown(r) if r == "phase_containment_unknown")
    );
    let receipt = ExitOutcome {
        success: true,
        code: Some(0),
        signal: None,
        high_water_bytes: 0,
        cancelled: false,
        containment_empty: true,
        supervision_error: None,
    };
    write_json_atomically(&lifecycle.join("receipt.json"), &receipt).unwrap();
    let lease = acquired(claim_maintenance(&fixture.target).unwrap());
    assert!(lifecycle.join("proof.json").exists());
    drop(lease);
    write_json_atomically(
        &fixture.layout.worker_state_path(),
        &serde_json::json!({"version":1,"pid":std::process::id()}),
    )
    .unwrap();
    assert!(
        matches!(claim_maintenance(&fixture.target).unwrap(), MaintenanceAdmission::Unknown(r) if r == "legacy_quiescence_required")
    );
    assert!(fixture.layout.worker_state_path().exists());
}

#[test]
fn dc_s2_waiter_on_detached_incarnation_cannot_write_fresh_public_root() {
    use std::sync::mpsc;
    let fixture = Fixture::new();
    let root = fixture.layout.artifacts_root();
    let exclusive = open_locked(root.join(".use.lock"), LockMode::Exclusive).unwrap();
    let (opened_tx, opened_rx) = mpsc::channel();
    let (start_tx, start_rx) = mpsc::channel();
    let producer_root = root.clone();
    let producer = std::thread::spawn(move || {
        crate::storage::locks::before_lock_test_hook(move || {
            opened_tx.send(()).unwrap();
            start_rx.recv_timeout(Duration::from_secs(10)).unwrap();
        });
        ArtifactUseLease::acquire_shared(&producer_root)
    });
    opened_rx.recv_timeout(Duration::from_secs(10)).unwrap();
    let detached = fixture.layout.storage_root().join("detached");
    let moved = fs::rename(&root, &detached);
    #[cfg(windows)]
    {
        // An open descendant prevents directory replacement on Windows.
        // Exercise that real exclusion and let the waiting producer use
        // only the unchanged physical root after its owner releases it.
        let error = moved.unwrap_err();
        assert!(matches!(error.raw_os_error(), Some(5 | 32)), "{error}");
        let identity = path_identity(&root).unwrap();
        assert!(!detached.exists());
        start_tx.send(()).unwrap();
        drop(exclusive);
        let lease = producer.join().unwrap().unwrap();
        lease.revalidate().unwrap();
        assert_eq!(lease.identity, identity);
    }
    #[cfg(not(windows))]
    {
        moved.unwrap();
        drop(ArtifactUseLease::acquire_shared(&root).unwrap());
        start_tx.send(()).unwrap();
        drop(exclusive);
        assert!(producer.join().unwrap().is_err());
        assert!(observe_artifact_cohort(&root).unwrap().is_some());
    }
}

#[test]
fn dc_s2_worker_launch_evidence_without_lifecycle_is_unknown() {
    let fixture = Fixture::new();
    let root = fixture
        .layout
        .storage_root()
        .join("workers/worker-incomplete");
    fs::create_dir_all(&root).unwrap();
    fs::write(root.join("request.json"), b"execution evidence").unwrap();
    assert!(
        matches!(claim_maintenance(&fixture.target).unwrap(), MaintenanceAdmission::Unknown(r) if r == "phase_execution_evidence_without_lifecycle")
    );
    assert!(root.join("request.json").exists());
}

#[test]
fn dc_s2_exact_borrowed_writer_requires_exclusive_exact_destination() {
    let fixture = Fixture::new();
    let writer = open_locked(fixture.layout.writer_lock_path(), LockMode::Exclusive).unwrap();
    let lease = acquired(claim_maintenance_with_owned(&fixture.target, &writer).unwrap());
    assert!(lease.artifact_cohort_verified().unwrap());
    assert_eq!(lease.target(), &fixture.target);
    drop(lease);
    drop(writer);
    let shared = open_locked(fixture.layout.writer_lock_path(), LockMode::Shared).unwrap();
    assert!(claim_maintenance_with_owned(&fixture.target, &shared).is_err());
    let foreign = open_locked(fixture.root.join("foreign.lock"), LockMode::Exclusive).unwrap();
    assert!(claim_maintenance_with_owned(&fixture.target, &foreign).is_err());
}

#[test]
fn dc_s2_writer_worker_and_startup_contention_are_nonblocking() {
    let fixture = Fixture::new();
    for (path, reason) in [
        (fixture.layout.writer_lock_path(), "writer_in_use"),
        (fixture.layout.worker_lock_path(), "worker_in_use"),
    ] {
        let held = open_locked(path, LockMode::Exclusive).unwrap();
        let started = Instant::now();
        assert!(
            matches!(claim_maintenance(&fixture.target).unwrap(), MaintenanceAdmission::Deferred(r) if r == reason)
        );
        assert!(started.elapsed() < Duration::from_secs(1));
        drop(held);
    }
    let startup = fixture
        .layout
        .phase_workspace_root()
        .join(".lifecycle-starting");
    fs::create_dir_all(&startup).unwrap();
    let held = open_locked(startup.join("lease"), LockMode::Exclusive).unwrap();
    assert!(
        matches!(claim_maintenance(&fixture.target).unwrap(), MaintenanceAdmission::Deferred(r) if r == "startup_in_use")
    );
    drop(held);
    let lease = acquired(claim_maintenance(&fixture.target).unwrap());
    assert!(
        try_open_existing_locked(&startup.join("lease"), LockMode::Exclusive)
            .unwrap()
            .is_none()
    );
    drop(lease);
}

#[test]
fn dc_s2_missing_startup_lease_keeps_unknown_evidence() {
    let fixture = Fixture::new();
    let startup = fixture
        .layout
        .phase_workspace_root()
        .join(".lifecycle-unknown");
    fs::create_dir_all(&startup).unwrap();
    fs::write(startup.join("request.json"), b"launch evidence").unwrap();
    assert!(
        matches!(claim_maintenance(&fixture.target).unwrap(), MaintenanceAdmission::Unknown(r) if r.contains("startup_lease_unknown"))
    );
    assert_eq!(
        fs::read(startup.join("request.json")).unwrap(),
        b"launch evidence"
    );
    assert!(!startup.join("lease").exists());
}

#[test]
fn dc_s2_owned_state_transition_never_waits_or_holds_state_during_validation() {
    let fixture = Fixture::new();
    let lease = acquired(claim_maintenance(&fixture.target).unwrap());
    let state = open_locked(fixture.layout.state_lock_path(), LockMode::Shared).unwrap();
    assert_eq!(lease.with_state_lock(|| Ok(7)).unwrap(), None);
    drop(state);
    assert_eq!(lease.with_state_lock(|| Ok(7)).unwrap(), Some(7));
}

#[test]
fn dc_s2_producer_and_collector_exclude_whole_artifact_operation() {
    let fixture = Fixture::new();
    let producer = ArtifactUseLease::acquire_shared(&fixture.layout.artifacts_root()).unwrap();
    assert!(
        matches!(claim_maintenance(&fixture.target).unwrap(), MaintenanceAdmission::Deferred(r) if r == "artifact_root_in_use")
    );
    fs::write(
        fixture.layout.artifacts_root().join("produced"),
        b"still protected",
    )
    .unwrap();
    assert!(
        ArtifactUseLease::try_exclusive(&fixture.layout.artifacts_root())
            .unwrap()
            .is_none()
    );
    drop(producer);
    let lease = acquired(claim_maintenance(&fixture.target).unwrap());
    assert!(try_open_existing_locked(
        &fixture.layout.artifacts_root().join(".use.lock"),
        LockMode::Shared
    )
    .unwrap()
    .is_none());
    drop(lease);
}

#[test]
fn dc_s2_direct_reader_and_alternate_manifest_exclude_collector() {
    let fixture = Fixture::new();
    let (target, layout) = fixture.direct();
    let reader = DirectStore::new(layout.clone())
        .unwrap()
        .begin_read()
        .unwrap();
    assert!(
        matches!(claim_maintenance(&target).unwrap(), MaintenanceAdmission::Deferred(r) if r == "writer_in_use")
    );
    let alternate = DirectLayout::new(
        layout.db_path(),
        fixture.target.state_root.join("other-manifest.json"),
    );
    let mut alt_target = target.clone();
    alt_target.direct_pair = Some(DirectPair {
        database: alternate.db_path().to_owned(),
        manifest: alternate.manifest_path().to_owned(),
    });
    drop(ArtifactUseLease::acquire_shared(&alternate.artifact_root_path()).unwrap());
    assert!(
        matches!(claim_maintenance(&alt_target).unwrap(), MaintenanceAdmission::Unknown(r) if r == "direct_registered_pair_overlap")
    );
    assert!(DatabaseUseLease::try_exclusive(layout.db_path())
        .unwrap()
        .is_none());
    drop(reader);
    assert!(DatabaseUseLease::try_exclusive(layout.db_path())
        .unwrap()
        .is_some());
}

#[test]
fn dc_s2_direct_borrowed_session_truthfully_defers_active_companions() {
    let fixture = Fixture::new();
    let (target, layout) = fixture.direct();
    let session = DirectStore::new(layout).unwrap().begin_write().unwrap();
    let started = Instant::now();
    assert!(
        matches!(claim_maintenance_with_owned(&target, session.writer_lease().unwrap()).unwrap(), MaintenanceAdmission::Deferred(r) if r == "database_parent_in_use")
    );
    assert!(started.elapsed() < Duration::from_secs(1));
    drop(session);
    let lease = acquired(claim_maintenance(&target).unwrap());
    assert!(lease.artifact_cohort_verified().unwrap());
}

#[test]
fn dc_s2_managed_borrowed_session_defers_active_reference_use_without_deadlock() {
    let fixture = Fixture::new();
    let session = ManagedStore::new(fixture.layout.clone())
        .begin_write()
        .unwrap();
    let started = Instant::now();
    assert!(
        matches!(claim_maintenance_with_owned(&fixture.target, session.writer_lease().unwrap()).unwrap(), MaintenanceAdmission::Deferred(reason) if reason == "artifact_root_in_use")
    );
    assert!(started.elapsed() < Duration::from_secs(1));
    drop(session);
    let lease = acquired(claim_maintenance(&fixture.target).unwrap());
    assert!(lease.artifact_cohort_verified().unwrap());
}

#[test]
fn dc_s2_registered_shared_manifest_and_shared_database_are_retained() {
    for shared_database in [true, false] {
        let fixture = Fixture::new();
        let (target, layout) = fixture.direct();
        let alternate = if shared_database {
            DirectLayout::new(
                layout.db_path(),
                fixture.target.state_root.join("alternate.json"),
            )
        } else {
            DirectLayout::new(
                fixture.target.state_root.join("alternate.ldb"),
                layout.manifest_path(),
            )
        };
        register_direct_pair(&alternate).unwrap();
        assert!(
            matches!(claim_maintenance(&target).unwrap(), MaintenanceAdmission::Unknown(r) if r == "direct_registered_pair_overlap")
        );
    }
}

#[test]
fn dc_s2_guarded_creation_and_controlled_proof_are_incarnation_bound() {
    let fixture = Fixture::new();
    let lease = acquired(claim_maintenance(&fixture.target).unwrap());
    assert!(lease.artifact_cohort_verified().unwrap());
    assert!(!lease.cohort_verified().unwrap());
    let record = lease.cohort_record().unwrap();
    let path = lease.cohort_record_path();
    write_json_atomically(&path, &record).unwrap();
    assert!(lease.cohort_verified().unwrap());
    let old = fixture.layout.artifacts_root();
    let artifact_record = fs::read(old.join(".use-cohort.json")).unwrap();
    let detached = fixture.layout.storage_root().join("detached-artifacts");
    #[cfg(windows)]
    {
        let error = fs::rename(&old, &detached).unwrap_err();
        assert!(matches!(error.raw_os_error(), Some(5 | 32)), "{error}");
        lease.revalidate().unwrap();
        drop(lease);
    }
    fs::rename(&old, &detached).unwrap();
    drop(ArtifactUseLease::acquire_shared(&old).unwrap());
    #[cfg(not(windows))]
    {
        assert!(lease.revalidate().is_err());
        drop(lease);
    }
    // Copying the old proof onto a new incarnation is not authority.
    fs::write(old.join(".use-cohort.json"), artifact_record).unwrap();
    let fresh = acquired(claim_maintenance(&fixture.target).unwrap());
    assert!(!fresh.artifact_cohort_verified().unwrap());
    assert!(!fresh.cohort_verified().unwrap());
}

#[test]
fn dc_s2_preexisting_root_never_becomes_modern_from_guard_acquisition() {
    let fixture = Fixture::new();
    let root = fixture.root.join("preexisting");
    fs::create_dir(&root).unwrap();
    fs::write(root.join("legacy"), b"unknown").unwrap();
    drop(ArtifactUseLease::acquire_shared(&root).unwrap());
    assert!(!root.join(".use-cohort.json").exists());
    assert!(observe_artifact_cohort(&root).unwrap().is_none());
}

#[test]
fn dc_s2_inventory_cohort_observer_is_noncreating_and_validates_lock_identity() {
    let fixture = Fixture::new();
    let root = fixture.root.join("missing");
    assert!(observe_artifact_cohort(&root).is_err());
    assert!(!root.exists());
    let root = fixture.root.join("existing");
    fs::create_dir(&root).unwrap();
    fs::write(root.join(".use-cohort.json"), b"true").unwrap();
    assert!(observe_artifact_cohort(&root).is_err());
    assert!(!root.join(".use.lock").exists());
    let root = fixture.layout.artifacts_root();
    let before = fs::read(root.join(".use-cohort.json")).unwrap();
    assert!(observe_artifact_cohort(&root).unwrap().is_some());
    assert_eq!(fs::read(root.join(".use-cohort.json")).unwrap(), before);
    fs::remove_file(root.join(".use.lock")).unwrap();
    drop(open_locked(root.join(".use.lock"), LockMode::Shared).unwrap());
    assert!(observe_artifact_cohort(&root).unwrap().is_none());
}

#[cfg(unix)]
#[test]
fn dc_s2_cohort_recycled_numeric_lock_identity_does_not_restore_creation() {
    let fixture = Fixture::new();
    let root = fixture.layout.artifacts_root();
    let path = root.join(".use.lock");
    let mut record: ArtifactCohortRecord =
        serde_json::from_slice(&fs::read(root.join(".use-cohort.json")).unwrap()).unwrap();
    assert!(observe_artifact_cohort(&root).unwrap().is_some());
    fs::remove_file(&path).unwrap();
    drop(open_locked(&path, LockMode::Shared).unwrap());
    // Deterministically model inode ABA even on an allocator that did not
    // recycle this time: the stale tuple now equals the replacement tuple.
    // The creation nonce remains the old one; no old FD is retained.
    record.coordination = path_identity(&path).unwrap();
    write_json_atomically(&root.join(".use-cohort.json"), &record).unwrap();
    let before_record = fs::read(root.join(".use-cohort.json")).unwrap();
    let before_lock = fs::read(&path).unwrap();
    assert!(before_lock.is_empty());
    assert!(observe_artifact_cohort(&root).unwrap().is_none());
    assert_eq!(fs::read(&path).unwrap(), before_lock);
    assert_eq!(
        fs::read(root.join(".use-cohort.json")).unwrap(),
        before_record
    );
}

#[test]
fn dc_s2_cohort_unknown_or_corrupt_creation_header_never_repairs_on_use_or_observation() {
    for corrupt in [false, true] {
        let fixture = Fixture::new();
        let root = fixture.layout.artifacts_root();
        let path = root.join(".use.lock");
        let bytes = if corrupt {
            let mut bytes = fs::read(&path).unwrap();
            bytes[9] ^= 1;
            bytes
        } else {
            Vec::new()
        };
        fs::write(&path, &bytes).unwrap();
        let before = fs::read(root.join(".use-cohort.json")).unwrap();
        assert!(observe_artifact_cohort(&root).unwrap().is_none());
        let reader = ArtifactUseLease::acquire_shared(&root).unwrap();
        assert!(!reader.cohort_verified().unwrap());
        drop(reader);
        assert_eq!(fs::read(&path).unwrap(), bytes);
        assert_eq!(fs::read(root.join(".use-cohort.json")).unwrap(), before);
    }
}

#[test]
fn dc_s2_fresh_creation_header_is_bound_and_really_downgraded_to_shared() {
    let fixture = Fixture::new();
    let root = fixture.root.join("fresh-nonce-root");
    let first = ArtifactUseLease::acquire_shared(&root).unwrap();
    let record: ArtifactCohortRecord =
        serde_json::from_slice(&fs::read(root.join(".use-cohort.json")).unwrap()).unwrap();
    assert_eq!(record.version, 2);
    assert_eq!(
        first.lock.coordination_incarnation().unwrap(),
        Some(record.coordination_incarnation)
    );
    let second = try_open_existing_locked(&root.join(".use.lock"), LockMode::Shared)
        .unwrap()
        .expect("actual second shared handle must be admitted");
    assert!(
        try_open_existing_locked(&root.join(".use.lock"), LockMode::Exclusive)
            .unwrap()
            .is_none()
    );
    drop(first);
    drop(second);
    assert!(observe_artifact_cohort(&root).unwrap().is_some());
}

#[test]
fn dc_epoch_root_creation_nonce_is_bound_beyond_recycled_numeric_metadata() {
    let fixture = Fixture::new();
    let (_layout, domain) = tracked_domain(&fixture, "nonce-bound-epoch");
    let before = observed(&domain);
    let root = domain.artifact_root();
    let mut nonce = before.record.use_incarnation;
    nonce[0] ^= 1;
    fs::write(
        root.join(".use.lock"),
        crate::storage::locks::encode_coordination_incarnation(nonce),
    )
    .unwrap();
    let cohort_path = root.join(".use-cohort.json");
    let mut cohort: ArtifactCohortRecord =
        serde_json::from_slice(&fs::read(&cohort_path).unwrap()).unwrap();
    cohort.coordination_incarnation = nonce;
    // Keep the same cohort and lock inode IDs while changing their bound
    // creation generation; the old reference epoch must not become valid.
    fs::write(&cohort_path, serde_json::to_vec(&cohort).unwrap()).unwrap();
    assert_eq!(path_identity(&cohort_path).unwrap(), before.record.cohort);
    assert_eq!(
        path_identity(&root.join(".use.lock")).unwrap(),
        before.record.use_lock
    );
    assert!(matches!(
        observe_reference_epoch(&domain).unwrap(),
        EpochObservation::Pending(_)
    ));
    assert!(ReferenceMutation::begin_in_domain(&domain).is_err());
    assert_eq!(read_reference_epoch(root).unwrap(), before);
}

#[test]
fn dc_s2_legacy_cohort_v1_is_not_upgraded_by_read_or_guard_acquisition() {
    let fixture = Fixture::new();
    let root = fixture.layout.artifacts_root();
    let record_path = root.join(".use-cohort.json");
    let mut record: serde_json::Value =
        serde_json::from_slice(&fs::read(&record_path).unwrap()).unwrap();
    record["version"] = 1.into();
    record
        .as_object_mut()
        .unwrap()
        .remove("coordination_incarnation");
    fs::write(&record_path, serde_json::to_vec(&record).unwrap()).unwrap();
    let before = fs::read(&record_path).unwrap();
    assert!(observe_artifact_cohort(&root).unwrap().is_none());
    drop(ArtifactUseLease::acquire_shared(&root).unwrap());
    assert_eq!(fs::read(&record_path).unwrap(), before);
}

#[cfg(unix)]
#[test]
fn dc_s2_hardlinks_symlinks_and_case_aliases_cannot_bypass_resource_guard() {
    use std::os::unix::fs::symlink;
    let fixture = Fixture::new();
    let database = fixture.root.join("Graph.ldb");
    fs::write(&database, b"db").unwrap();
    let held = DatabaseUseLease::acquire_shared(&database).unwrap();
    assert!(
        DatabaseUseLease::try_exclusive(&fixture.root.join("graph.ldb"))
            .unwrap()
            .is_none()
    );
    let alias = fixture.root.join("alias.ldb");
    symlink(&database, &alias).unwrap();
    assert!(DatabaseUseLease::acquire_shared(&alias).is_err());
    fs::remove_file(&alias).unwrap();
    fs::hard_link(&database, &alias).unwrap();
    assert!(DatabaseUseLease::acquire_shared(&alias).is_err());
    drop(held);
}

#[test]
fn dc_s2_replaced_writer_inode_does_not_validate_borrowed_authority() {
    let fixture = Fixture::new();
    let path = fixture.layout.writer_lock_path();
    let writer = open_locked(&path, LockMode::Exclusive).unwrap();
    fs::remove_file(&path).unwrap();
    drop(open_locked(&path, LockMode::Shared).unwrap());
    assert!(claim_maintenance_with_owned(&fixture.target, &writer).is_err());
}

// Test-only owning preparation: all paths and budgeted buffers stay outside
// the primitive's authority callback, including errors and panic unwind.
struct FixedEpochPaths {
    root: PathBuf,
    destination: PathBuf,
    writer: PathBuf,
    root_use: PathBuf,
    cohort: PathBuf,
    epoch: PathBuf,
    activity: PathBuf,
    serial: PathBuf,
    references: [Option<PathBuf>; 2],
}
impl FixedEpochPaths {
    fn new(domain: &ReferenceDomain) -> Self {
        Self {
            root: domain.artifact_root.clone(),
            destination: domain.destination_root.clone(),
            writer: domain.writer_path.clone(),
            root_use: domain.artifact_root.join(".use.lock"),
            cohort: domain.artifact_root.join(".use-cohort.json"),
            epoch: domain.artifact_root.join(REFERENCE_EPOCH_FILE),
            activity: domain.artifact_root.join(REFERENCE_ACTIVITY_FILE),
            serial: domain.artifact_root.join(REFERENCE_SERIAL_FILE),
            references: domain.reference_roots.clone(),
        }
    }
    fn borrow(&self) -> CanonicalEpochPaths<'_> {
        CanonicalEpochPaths {
            root: &self.root,
            destination: &self.destination,
            writer: &self.writer,
            root_use: &self.root_use,
            cohort: &self.cohort,
            epoch: &self.epoch,
            activity: &self.activity,
            serial: &self.serial,
            reference_roots: [self.references[0].as_deref(), self.references[1].as_deref()],
        }
    }
}
struct FixedEpochBuffers {
    memory: crate::storage::maintenance::collection::budget::CleanupMemory,
    scratch: crate::storage::locks::FixedControlScratch,
    prepared: crate::storage::maintenance::collection::budget::ReservedBytes,
    read: crate::storage::maintenance::collection::budget::ReservedBytes,
}
impl FixedEpochBuffers {
    fn new() -> Self {
        use {
            crate::storage::locks::FixedControlScratch,
            crate::storage::maintenance::collection::budget::CleanupMemory,
        };
        let memory = CleanupMemory::new(1024 * 1024).unwrap();
        let scratch = FixedControlScratch::new(
            memory
                .reserve(FixedControlScratch::required_bytes())
                .unwrap(),
        )
        .unwrap();
        let prepared = memory
            .reserve(2 * REFERENCE_EPOCH_SIZE)
            .unwrap()
            .bytes(2 * REFERENCE_EPOCH_SIZE)
            .unwrap();
        let read = memory
            .reserve(REFERENCE_EPOCH_SIZE)
            .unwrap()
            .bytes(REFERENCE_EPOCH_SIZE)
            .unwrap();
        Self {
            memory,
            scratch,
            prepared,
            read,
        }
    }
}
fn fixed_epoch_guards(layout: &ManagedLayout) -> (WriterLease, ArtifactUseLease) {
    let writer = open_locked(layout.writer_lock_path(), LockMode::Exclusive).unwrap();
    let root = ArtifactUseLease::try_exclusive(&layout.artifacts_root())
        .unwrap()
        .unwrap();
    (writer, root)
}
fn fixed_epoch_controls_released(paths: &FixedEpochPaths) {
    for path in [&paths.activity, &paths.serial] {
        assert!(try_open_existing_locked(path, LockMode::Exclusive)
            .unwrap()
            .is_some());
    }
}

#[test]
fn dc_fixed_epoch_exact_compare_precedes_increment_and_retains_real_controls() {
    use crate::storage::maintenance::collection::budget::MutationGrant;
    let fixture = Fixture::new();
    let (layout, domain) = tracked_domain(&fixture, "fixed-advance");
    let expected = observed(&domain);
    let paths = FixedEpochPaths::new(&domain);
    let mut buffers = FixedEpochBuffers::new();
    let frame = prepare_canonical_epoch_frame(
        paths.borrow(),
        &expected,
        &mut buffers.prepared,
        &mut buffers.read,
        &mut buffers.scratch,
    )
    .unwrap();
    let (writer, root) = fixed_epoch_guards(&layout);
    let mut called = false;
    let advance = with_canonical_epoch_advance(
        &frame,
        &writer,
        &root,
        &mut buffers.read,
        &mut buffers.scratch,
        &mut MutationGrant::for_test(100, std::time::Duration::from_secs(10)),
        &mut |advance| {
            called = true;
            assert_eq!(advance.before, expected.counter());
            assert_eq!(advance.after, expected.counter() + 1);
            for path in [&paths.activity, &paths.serial] {
                assert!(try_open_existing_locked(path, LockMode::Exclusive)
                    .unwrap()
                    .is_none());
            }
            assert!(matches!(
                observe_reference_epoch(&domain).unwrap(),
                EpochObservation::Pending(_)
            ));
            Ok(())
        },
    )
    .unwrap();
    assert!(called);
    fixed_epoch_controls_released(&paths);
    assert!(writer
        .verifies(&layout.writer_lock_path(), LockMode::Exclusive)
        .unwrap());
    root.revalidate().unwrap();
    drop(root);
    assert_eq!(observed(&domain).counter(), advance.after);
    assert!(buffers.memory.used() <= buffers.memory.limit());
}

#[test]
fn dc_fixed_epoch_stale_preparation_never_adopts_an_unrelated_increment() {
    use {
        crate::storage::locks::FixedControlError, crate::storage::locks::FixedControlProblem,
        crate::storage::maintenance::collection::budget::MutationGrant,
    };
    let fixture = Fixture::new();
    let (layout, domain) = tracked_domain(&fixture, "fixed-stale");
    let expected = observed(&domain);
    let paths = FixedEpochPaths::new(&domain);
    let mut buffers = FixedEpochBuffers::new();
    let frame = prepare_canonical_epoch_frame(
        paths.borrow(),
        &expected,
        &mut buffers.prepared,
        &mut buffers.read,
        &mut buffers.scratch,
    )
    .unwrap();
    drop(ReferenceMutation::begin_in_domain(&domain).unwrap());
    let before = fs::read(&paths.epoch).unwrap();
    let (writer, root) = fixed_epoch_guards(&layout);
    let mut called = false;
    assert!(matches!(
        with_canonical_epoch_advance(
            &frame,
            &writer,
            &root,
            &mut buffers.read,
            &mut buffers.scratch,
            &mut MutationGrant::for_test(100, std::time::Duration::from_secs(10)),
            &mut |_| {
                called = true;
                Ok(())
            }
        ),
        Err(FixedControlError::Invalid(
            FixedControlProblem::EpochMismatch
        ))
    ));
    assert!(!called);
    assert_eq!(fs::read(&paths.epoch).unwrap(), before);
    fixed_epoch_controls_released(&paths);
}

#[test]
fn dc_fixed_epoch_rejects_shared_writer_and_shared_root_without_reacquiring_them() {
    use {
        crate::storage::locks::FixedControlError, crate::storage::locks::FixedControlProblem,
        crate::storage::maintenance::collection::budget::MutationGrant,
    };
    let fixture = Fixture::new();
    let (layout, domain) = tracked_domain(&fixture, "fixed-wrong-guards");
    let expected = observed(&domain);
    let paths = FixedEpochPaths::new(&domain);
    let mut buffers = FixedEpochBuffers::new();
    let frame = prepare_canonical_epoch_frame(
        paths.borrow(),
        &expected,
        &mut buffers.prepared,
        &mut buffers.read,
        &mut buffers.scratch,
    )
    .unwrap();
    let shared_writer = open_locked(layout.writer_lock_path(), LockMode::Shared).unwrap();
    let root = ArtifactUseLease::try_exclusive(&layout.artifacts_root())
        .unwrap()
        .unwrap();
    let before = fs::read(&paths.epoch).unwrap();
    assert!(matches!(
        with_canonical_epoch_advance(
            &frame,
            &shared_writer,
            &root,
            &mut buffers.read,
            &mut buffers.scratch,
            &mut MutationGrant::for_test(100, std::time::Duration::from_secs(10)),
            &mut |_| panic!("not admitted")
        ),
        Err(FixedControlError::Invalid(
            FixedControlProblem::GuardMismatch
        ))
    ));
    assert_eq!(fs::read(&paths.epoch).unwrap(), before);
    drop(root);
    drop(shared_writer);
    let writer = open_locked(layout.writer_lock_path(), LockMode::Exclusive).unwrap();
    let shared_root = ArtifactUseLease::acquire_in_domain(&domain).unwrap();
    let before = fs::read(&paths.epoch).unwrap();
    assert!(matches!(
        with_canonical_epoch_advance(
            &frame,
            &writer,
            &shared_root,
            &mut buffers.read,
            &mut buffers.scratch,
            &mut MutationGrant::for_test(100, std::time::Duration::from_secs(10)),
            &mut |_| panic!("not admitted")
        ),
        Err(FixedControlError::Invalid(
            FixedControlProblem::GuardMismatch
        ))
    ));
    assert_eq!(fs::read(&paths.epoch).unwrap(), before);
}

#[test]
fn dc_fixed_epoch_activity_contention_returns_and_preserves_caller_ownership() {
    use {
        crate::storage::locks::FixedControlError, crate::storage::locks::FixedControlProblem,
        crate::storage::maintenance::collection::budget::MutationGrant,
    };
    let fixture = Fixture::new();
    let (layout, domain) = tracked_domain(&fixture, "fixed-contention");
    let expected = observed(&domain);
    let paths = FixedEpochPaths::new(&domain);
    let mut buffers = FixedEpochBuffers::new();
    let frame = prepare_canonical_epoch_frame(
        paths.borrow(),
        &expected,
        &mut buffers.prepared,
        &mut buffers.read,
        &mut buffers.scratch,
    )
    .unwrap();
    let (writer, root) = fixed_epoch_guards(&layout);
    let activity = try_open_existing_locked(&paths.activity, LockMode::Shared)
        .unwrap()
        .unwrap();
    let before = fs::read(&paths.epoch).unwrap();
    assert!(matches!(
        with_canonical_epoch_advance(
            &frame,
            &writer,
            &root,
            &mut buffers.read,
            &mut buffers.scratch,
            &mut MutationGrant::for_test(100, std::time::Duration::from_secs(10)),
            &mut |_| panic!("not admitted")
        ),
        Err(FixedControlError::Invalid(FixedControlProblem::Busy))
    ));
    assert_eq!(fs::read(&paths.epoch).unwrap(), before);
    assert!(writer
        .verifies(&layout.writer_lock_path(), LockMode::Exclusive)
        .unwrap());
    root.revalidate().unwrap();
    drop(activity);
    fixed_epoch_controls_released(&paths);
}

#[test]
fn dc_fixed_epoch_cohort_or_control_replacement_rejects_before_effect() {
    use crate::storage::maintenance::collection::budget::MutationGrant;
    for replace_cohort in [false, true] {
        let fixture = Fixture::new();
        let (layout, domain) = tracked_domain(&fixture, "fixed-control-replaced");
        let expected = observed(&domain);
        let paths = FixedEpochPaths::new(&domain);
        let mut buffers = FixedEpochBuffers::new();
        let frame = prepare_canonical_epoch_frame(
            paths.borrow(),
            &expected,
            &mut buffers.prepared,
            &mut buffers.read,
            &mut buffers.scratch,
        )
        .unwrap();
        let target = if replace_cohort {
            &paths.cohort
        } else {
            &paths.serial
        };
        let bytes = fs::read(target).unwrap();
        fs::rename(target, target.with_extension("old")).unwrap();
        fs::write(target, bytes).unwrap();
        let before = fs::read(&paths.epoch).unwrap();
        let (writer, root) = fixed_epoch_guards(&layout);
        assert!(with_canonical_epoch_advance(
            &frame,
            &writer,
            &root,
            &mut buffers.read,
            &mut buffers.scratch,
            &mut MutationGrant::for_test(100, std::time::Duration::from_secs(10)),
            &mut |_| panic!("not admitted")
        )
        .is_err());
        assert_eq!(fs::read(&paths.epoch).unwrap(), before);
        fixed_epoch_controls_released(&paths);
    }
}

#[test]
fn dc_fixed_epoch_replaced_root_with_same_control_inodes_is_not_the_same_domain() {
    use crate::storage::maintenance::collection::budget::MutationGrant;
    let fixture = Fixture::new();
    let (layout, domain) = tracked_domain(&fixture, "fixed-root-replaced");
    let expected = observed(&domain);
    let paths = FixedEpochPaths::new(&domain);
    let mut buffers = FixedEpochBuffers::new();
    let frame = prepare_canonical_epoch_frame(
        paths.borrow(),
        &expected,
        &mut buffers.prepared,
        &mut buffers.read,
        &mut buffers.scratch,
    )
    .unwrap();
    let (writer, root) = fixed_epoch_guards(&layout);
    let old = paths.root.with_extension("old");
    #[cfg(windows)]
    {
        let error = fs::rename(&paths.root, &old).unwrap_err();
        assert!(matches!(error.raw_os_error(), Some(5 | 32)), "{error}");
        root.revalidate().unwrap();
        drop(root);
        drop(writer);
    }
    fs::rename(&paths.root, &old).unwrap();
    fs::create_dir(&paths.root).unwrap();
    for entry in fs::read_dir(&old).unwrap() {
        let entry = entry.unwrap();
        fs::rename(entry.path(), paths.root.join(entry.file_name())).unwrap();
    }
    #[cfg(windows)]
    let (writer, root) = fixed_epoch_guards(&layout);
    let before = fs::read(&paths.epoch).unwrap();
    assert!(with_canonical_epoch_advance(
        &frame,
        &writer,
        &root,
        &mut buffers.read,
        &mut buffers.scratch,
        &mut MutationGrant::for_test(100, std::time::Duration::from_secs(10)),
        &mut |_| panic!("not admitted")
    )
    .is_err());
    assert_eq!(fs::read(&paths.epoch).unwrap(), before);
    fixed_epoch_controls_released(&paths);
}

#[test]
fn dc_fixed_epoch_callback_error_and_unwind_release_owned_controls_only() {
    use {
        crate::storage::locks::FixedControlError, crate::storage::locks::FixedControlProblem,
        crate::storage::maintenance::collection::budget::MutationGrant,
    };
    for panic_in_callback in [false, true] {
        let fixture = Fixture::new();
        let (layout, domain) = tracked_domain(&fixture, "fixed-callback-exit");
        let expected = observed(&domain);
        let paths = FixedEpochPaths::new(&domain);
        let mut buffers = FixedEpochBuffers::new();
        let frame = prepare_canonical_epoch_frame(
            paths.borrow(),
            &expected,
            &mut buffers.prepared,
            &mut buffers.read,
            &mut buffers.scratch,
        )
        .unwrap();
        let (writer, root) = fixed_epoch_guards(&layout);
        let memory_before = buffers.memory.used();
        let mut callback = |_| -> Result<(), FixedControlError> {
            if panic_in_callback {
                panic!("fixture callback unwind");
            }
            Err(FixedControlError::Invalid(
                FixedControlProblem::InvalidRecord,
            ))
        };
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            with_canonical_epoch_advance(
                &frame,
                &writer,
                &root,
                &mut buffers.read,
                &mut buffers.scratch,
                &mut MutationGrant::for_test(100, std::time::Duration::from_secs(10)),
                &mut callback,
            )
        }));
        if panic_in_callback {
            assert!(result.is_err());
        } else {
            assert!(result.unwrap().is_err());
        }
        fixed_epoch_controls_released(&paths);
        assert!(writer
            .verifies(&layout.writer_lock_path(), LockMode::Exclusive)
            .unwrap());
        root.revalidate().unwrap();
        drop(root);
        assert_eq!(observed(&domain).counter(), expected.counter() + 1);
        assert_eq!(buffers.memory.used(), memory_before);
    }
}

#[test]
fn dc_fixed_epoch_zero_and_short_grants_have_no_epoch_effect() {
    use crate::storage::maintenance::collection::budget::MutationGrant;
    for remaining in [0, 1, 16] {
        let fixture = Fixture::new();
        let (layout, domain) = tracked_domain(&fixture, "fixed-budget");
        let expected = observed(&domain);
        let paths = FixedEpochPaths::new(&domain);
        let mut buffers = FixedEpochBuffers::new();
        let frame = prepare_canonical_epoch_frame(
            paths.borrow(),
            &expected,
            &mut buffers.prepared,
            &mut buffers.read,
            &mut buffers.scratch,
        )
        .unwrap();
        let before = fs::read(&paths.epoch).unwrap();
        let (writer, root) = fixed_epoch_guards(&layout);
        let mut grant = MutationGrant::for_test(100, std::time::Duration::from_secs(10));
        grant.take_entries(100 - remaining).unwrap();
        assert!(with_canonical_epoch_advance(
            &frame,
            &writer,
            &root,
            &mut buffers.read,
            &mut buffers.scratch,
            &mut grant,
            &mut |_| panic!("not admitted")
        )
        .is_err());
        assert_eq!(fs::read(&paths.epoch).unwrap(), before);
        fixed_epoch_controls_released(&paths);
    }
}

#[test]
fn dc_fixed_epoch_complete_effect_reservation_allows_its_last_reserved_entry() {
    use crate::storage::maintenance::collection::budget::MutationGrant;
    let fixture = Fixture::new();
    let (layout, domain) = tracked_domain(&fixture, "fixed-exact-grant");
    let expected = observed(&domain);
    let paths = FixedEpochPaths::new(&domain);
    let mut buffers = FixedEpochBuffers::new();
    let frame = prepare_canonical_epoch_frame(
        paths.borrow(),
        &expected,
        &mut buffers.prepared,
        &mut buffers.read,
        &mut buffers.scratch,
    )
    .unwrap();
    let (writer, root) = fixed_epoch_guards(&layout);
    let mut grant = MutationGrant::for_test(17, std::time::Duration::from_secs(10));
    let mut called = false;
    with_canonical_epoch_advance(
        &frame,
        &writer,
        &root,
        &mut buffers.read,
        &mut buffers.scratch,
        &mut grant,
        &mut |_| {
            called = true;
            Ok(())
        },
    )
    .unwrap();
    assert!(called);
    assert_eq!(grant.remaining_entries(), 0);
    root.revalidate().unwrap();
    drop(root);
    assert_eq!(observed(&domain).counter(), expected.counter() + 1);
}

#[test]
fn dc_fixed_epoch_expired_grant_does_not_open_or_change_epoch_controls() {
    use crate::storage::maintenance::collection::budget::MutationGrant;
    let fixture = Fixture::new();
    let (layout, domain) = tracked_domain(&fixture, "fixed-expired");
    let expected = observed(&domain);
    let paths = FixedEpochPaths::new(&domain);
    let mut buffers = FixedEpochBuffers::new();
    let frame = prepare_canonical_epoch_frame(
        paths.borrow(),
        &expected,
        &mut buffers.prepared,
        &mut buffers.read,
        &mut buffers.scratch,
    )
    .unwrap();
    let before = fs::read(&paths.epoch).unwrap();
    let (writer, root) = fixed_epoch_guards(&layout);
    assert!(matches!(
        with_canonical_epoch_advance(
            &frame,
            &writer,
            &root,
            &mut buffers.read,
            &mut buffers.scratch,
            &mut MutationGrant::for_test(100, std::time::Duration::ZERO),
            &mut |_| panic!("not admitted")
        ),
        Err(crate::storage::locks::FixedControlError::Grant(
            crate::storage::maintenance::collection::budget::GrantExhausted::Time
        ))
    ));
    assert_eq!(fs::read(&paths.epoch).unwrap(), before);
    fixed_epoch_controls_released(&paths);
}

#[test]
fn dc_fixed_epoch_preparation_delay_does_not_consume_fresh_mutation_grant() {
    use crate::storage::maintenance::collection::budget::MutationGrant;
    let fixture = Fixture::new();
    let (layout, domain) = tracked_domain(&fixture, "fixed-slow-preparation");
    let expected = observed(&domain);
    let paths = FixedEpochPaths::new(&domain);
    let mut buffers = FixedEpochBuffers::new();
    let frame = prepare_canonical_epoch_frame(
        paths.borrow(),
        &expected,
        &mut buffers.prepared,
        &mut buffers.read,
        &mut buffers.scratch,
    )
    .unwrap();
    std::thread::sleep(std::time::Duration::from_millis(110));
    // Real writer ownership is available during the advisory pause.
    drop(
        try_open_existing_locked(&layout.writer_lock_path(), LockMode::Exclusive)
            .unwrap()
            .unwrap(),
    );
    let (writer, root) = fixed_epoch_guards(&layout);
    with_canonical_epoch_advance(
        &frame,
        &writer,
        &root,
        &mut buffers.read,
        &mut buffers.scratch,
        &mut MutationGrant::start(),
        &mut |_| Ok(()),
    )
    .unwrap();
    root.revalidate().unwrap();
    drop(root);
    assert_eq!(observed(&domain).counter(), expected.counter() + 1);
}

#[test]
fn dc_fixed_epoch_preparation_is_noncreating_and_rejects_exhausted_or_oversized_controls() {
    let fixture = Fixture::new();
    let (_layout, domain) = tracked_domain(&fixture, "fixed-preparation-errors");
    let mut expected = observed(&domain);
    let paths = FixedEpochPaths::new(&domain);
    let mut buffers = FixedEpochBuffers::new();
    let before = fs::read(&paths.epoch).unwrap();
    expected.record.counter = u64::MAX;
    assert!(prepare_canonical_epoch_frame(
        paths.borrow(),
        &expected,
        &mut buffers.prepared,
        &mut buffers.read,
        &mut buffers.scratch
    )
    .is_err());
    assert_eq!(fs::read(&paths.epoch).unwrap(), before);
    let expected = observed(&domain);
    fs::write(&paths.cohort, vec![b'x'; 1025]).unwrap();
    assert!(prepare_canonical_epoch_frame(
        paths.borrow(),
        &expected,
        &mut buffers.prepared,
        &mut buffers.read,
        &mut buffers.scratch
    )
    .is_err());
    fs::remove_file(&paths.cohort).unwrap();
    assert!(prepare_canonical_epoch_frame(
        paths.borrow(),
        &expected,
        &mut buffers.prepared,
        &mut buffers.read,
        &mut buffers.scratch
    )
    .is_err());
    assert!(!paths.cohort.exists());
    assert_eq!(fs::read(&paths.epoch).unwrap(), before);
}
