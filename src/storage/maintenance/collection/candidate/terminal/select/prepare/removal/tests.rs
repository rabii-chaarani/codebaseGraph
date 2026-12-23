use super::*;
use crate::storage::maintenance::{
    lifecycle::{
        admission::tests::Fixture,
        controls::{WorkspaceDisposition, WorkspaceRegistration},
        ownership::ReferenceMutation,
    },
    WorkCategory,
};
use crate::storage::{layout::create_fresh_reference_root, locks, run_workspace::RunWorkspace};

fn register_phase(f: &Fixture, run: &RunWorkspace, path: &Path) {
    let parent = run.phase_owner_scope().unwrap();
    let mutation = ReferenceMutation::begin_in_domain(parent.domain()).unwrap();
    let gate = locks::open_shared_coordination(&f.domain.workspace_startup_path()).unwrap();
    let fresh = create_fresh_reference_root(path).unwrap().unwrap();
    let dir = locks::RootedDirectory::open(path, fresh.identity()).unwrap();
    let owner =
        locks::create_new_coordination_in(&dir, b"lease.lock", &path.join("lease.lock")).unwrap();
    let phase = WorkspaceRegistration::create_with_parent(
        &fresh,
        parent.domain(),
        &mutation,
        &owner,
        3,
        Some(&parent),
    )
    .unwrap()
    .unwrap();
    drop(gate);
    phase
        .terminal(&owner, &mutation, WorkspaceDisposition::AbortedNotPublished)
        .unwrap();
}

fn selectable(f: &Fixture, path: &Path, category: WorkCategory) -> bool {
    let search = Search {
        target: &f.target,
        domain: &f.domain,
        memory: &f.memory,
        cancel: &|| false,
        category,
        after: None,
    };
    search
        .prepare_removal(path, &mut CandidateReport::default())
        .unwrap()
        .is_some()
}

#[test]
fn phase_proof_outlives_managed_run_selection() {
    let f = Fixture::new();
    let run = RunWorkspace::create_scoped(f.layout.runs_root(), &f.domain, None).unwrap();
    let phase = f.layout.phase_workspace_root().join("phase-1");
    register_phase(&f, &run, &phase);
    let path = run.retire_for_maintenance().unwrap();
    crate::storage::maintenance::lifecycle::ownership::tests::clear_fixture_receipts(&path);
    assert!(selectable(&f, &phase, WorkCategory::Phase));
    assert!(!selectable(&f, &path, WorkCategory::Run));
}

#[test]
fn managed_run_selection_requires_a_safe_phase_registry() {
    let f = Fixture::new();
    let run = RunWorkspace::create_scoped(f.layout.runs_root(), &f.domain, None).unwrap();
    let path = run.retire_for_maintenance().unwrap();
    crate::storage::maintenance::lifecycle::ownership::tests::clear_fixture_receipts(&path);
    let phases = f.layout.phase_workspace_root();
    assert!(selectable(&f, &path, WorkCategory::Run));
    std::fs::remove_dir(&phases).unwrap();
    assert!(selectable(&f, &path, WorkCategory::Run));
    std::fs::write(&phases, b"unexpected").unwrap();
    assert!(!selectable(&f, &path, WorkCategory::Run));
}
