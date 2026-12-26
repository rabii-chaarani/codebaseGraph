mod historical;

use super::RunWorkspace;
use crate::storage::{atomic::write_json_atomically, layout::generation::managed_generation_id};
use std::{fs, path::PathBuf};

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
