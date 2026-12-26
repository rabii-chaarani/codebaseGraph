use super::{
    remove::remove_validated_path, remove_run_root_confined, walk::validate_tree_has_no_symlinks,
};
use crate::storage::layout::generation::managed_generation_id;
use std::fs;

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
