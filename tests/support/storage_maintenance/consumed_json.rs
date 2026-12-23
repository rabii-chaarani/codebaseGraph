use super::*;
use crate::storage::maintenance::lifecycle::{
    controls::{JsonInput, StagingParent, WorkspaceOutputFile},
    origin::{record_completed_workspace_output, record_created_workspace_output},
};
use std::io::Write;

fn chunk(path: &Path) -> JsonInput {
    let mut writer = WorkspaceOutputFile::create_new(path).unwrap().unwrap();
    record_created_workspace_output(&writer).unwrap();
    writer.write_all(b"[1]").unwrap();
    let output = writer.finish().unwrap();
    record_completed_workspace_output(&output).unwrap();
    JsonInput::from_completed(&output)
}

#[test]
fn consumed_json_receipt_survives_until_real_terminal_collection() {
    let root = installed_fixture();
    let (storage, active, _) = committed(&root);
    prepare_canonical_fixture_registry(&storage, &active);
    let run = scoped_run(&storage);
    let staging = run.staging_root();
    let path = staging.join("file.json");
    let parent = StagingParent::pin(run.phase_owner_scope().unwrap()).unwrap();
    let input = chunk(&path);
    let receipts = run.root().join(".workspace-origins");
    let count = fs::read_dir(&receipts).unwrap().count();
    input.retire(&parent).unwrap();
    assert!(!path.exists());
    assert_eq!(fs::read_dir(&receipts).unwrap().count(), count);
    drop(parent);
    let terminal = run.retire_for_maintenance().unwrap();
    for _ in 0..128 {
        collector_attempt(&root);
        if !terminal.exists() {
            BehaviorSnapshot::observe(&root, 0).unwrap();
            return;
        }
    }
    panic!("consumed input stranded the run");
}

#[test]
fn consumed_json_preserves_replacements_links_and_changed_bytes() {
    let root = installed_fixture();
    let (storage, _, _) = committed(&root);
    let run = scoped_run(&storage);
    let staging = run.staging_root();
    let parent = StagingParent::pin(run.phase_owner_scope().unwrap()).unwrap();
    let path = staging.join("file.json");
    let input = chunk(&path);
    let second = staging.join("alias");
    fs::hard_link(&path, &second).unwrap();
    let _ = input.retire(&parent);
    assert_eq!(fs::read(&path).unwrap(), b"[1]");
    fs::remove_file(&second).unwrap();
    fs::write(&path, b"[2]").unwrap();
    let _ = input.retire(&parent);
    assert_eq!(fs::read(&path).unwrap(), b"[2]");
    fs::rename(&path, &second).unwrap();
    fs::write(&path, b"[1]").unwrap();
    let _ = input.retire(&parent);
    assert_eq!(fs::read(&path).unwrap(), b"[1]");
    drop(parent);
    run.retire_for_maintenance().unwrap();
    for _ in 0..8 {
        collector_attempt(&root);
    }
    assert_eq!(fs::read(&path).unwrap(), b"[1]");
    assert_eq!(fs::read(&second).unwrap(), b"[2]");
}

#[test]
fn consumed_json_requires_its_own_live_run_and_intact_receipt() {
    let root = installed_fixture();
    let (storage, _, _) = committed(&root);
    let run = scoped_run(&storage);
    let other = scoped_run(&storage);
    let path = run.staging_root().join("file.json");
    let receipts = run.root().join(".workspace-origins");
    let names = || {
        fs::read_dir(&receipts)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .collect::<BTreeSet<_>>()
    };
    let before = names();
    let input = chunk(&path);
    let wrong = StagingParent::pin(other.phase_owner_scope().unwrap()).unwrap();
    let _ = input.retire(&wrong);
    assert_eq!(fs::read(&path).unwrap(), b"[1]");
    let parent = StagingParent::pin(run.phase_owner_scope().unwrap()).unwrap();
    let after = names();
    let receipt = after.difference(&before).next().unwrap();
    fs::rename(receipt, root.path().join("displaced")).unwrap();
    let _ = input.retire(&parent);
    assert_eq!(fs::read(&path).unwrap(), b"[1]");
    assert!(!receipt.exists());
}
