use super::*;

#[test]
fn cleanup_barrier_records_its_absolute_origin() {
    let root = std::env::temp_dir().join(format!("run-origin-{}", managed_generation_id()));
    let mut workspace = RunWorkspace::create(root.join("runs"), None).unwrap();
    let relative = PathBuf::from("private-relative-phase-registry");
    workspace.set_cleanup_barrier(relative.clone()).unwrap();
    let stored: PathBuf =
        serde_json::from_slice(&fs::read(workspace.root().join("cleanup-barrier.json")).unwrap())
            .unwrap();
    assert!(stored.is_absolute());
    assert_eq!(stored, std::env::current_dir().unwrap().join(relative));
    workspace.finish().unwrap();
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn unanchored_persisted_barrier_cannot_authorize_orphan_cleanup() {
    let root = std::env::temp_dir().join(format!("run-unbound-{}", managed_generation_id()));
    let runs = root.join("runs");
    let workspace = RunWorkspace::create(&runs, None).unwrap();
    let candidate = workspace.candidate_root().join("partial.db");
    fs::write(
        &candidate,
        b"candidate still belongs to an unverified phase",
    )
    .unwrap();
    write_json_atomically(
        &workspace.root().join("cleanup-barrier.json"),
        &PathBuf::from("unbound-phase-registry"),
    )
    .unwrap();
    drop(workspace);
    let recovery = RunWorkspace::cleanup_orphans(&runs).unwrap();
    assert_eq!(recovery.deleted, 0);
    assert_eq!(recovery.skipped_locked, 1);
    assert!(candidate.is_file());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn confined_run_cleanup_is_idempotent() {
    let root = std::env::temp_dir().join(format!(
        "codebase-graph-run-cleanup-{}",
        managed_generation_id()
    ));
    let runs_root = root.join("runs");
    let run_root = runs_root.join("run-repeat");
    fs::create_dir_all(run_root.join("staging")).unwrap();
    fs::write(run_root.join("staging/source.rs"), "fn main() {}\n").unwrap();

    remove_run_root_confined(&run_root, &runs_root).unwrap();
    remove_run_root_confined(&run_root, &runs_root).unwrap();
    assert!(!run_root.exists());

    let raced_run_root = runs_root.join("run-raced");
    fs::create_dir_all(raced_run_root.join("candidate")).unwrap();
    validate_tree_has_no_symlinks(&raced_run_root).unwrap();
    fs::remove_dir_all(&raced_run_root).unwrap();
    remove_validated_path(&raced_run_root).unwrap();

    fs::remove_dir_all(root).unwrap();
}
