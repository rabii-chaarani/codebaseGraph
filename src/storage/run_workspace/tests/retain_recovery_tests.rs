use super::{RunPhase, RunWorkspace};
use crate::storage::locks::{try_open_locked_in_existing_parent, LockMode};
use std::fs;

#[test]
fn retain_for_recovery_preserves_journal_and_payload_but_releases_actual_lease() {
    let root = std::env::temp_dir().join(format!(
        "run-retain-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let workspace = RunWorkspace::create(&root, None).unwrap();
    workspace
        .mark_phase(RunPhase::Publishing, Some("published-test".into()), None)
        .unwrap();
    fs::write(
        workspace.staging_root().join("evidence"),
        b"owned recovery evidence",
    )
    .unwrap();
    let path = workspace.root().to_path_buf();
    let before = fs::read(workspace.journal_path()).unwrap();
    workspace.retain_for_recovery();
    assert_eq!(fs::read(path.join("journal.json")).unwrap(), before);
    assert_eq!(
        fs::read(path.join("staging/evidence")).unwrap(),
        b"owned recovery evidence"
    );
    assert!(
        try_open_locked_in_existing_parent(path.join("lease.lock"), LockMode::Exclusive)
            .unwrap()
            .is_some()
    );
    fs::remove_dir_all(root).unwrap();
}
