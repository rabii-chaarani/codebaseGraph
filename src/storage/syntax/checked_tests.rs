use super::*;
use std::{fs, path::PathBuf};

fn root() -> PathBuf {
    let path = crate::test_paths::unique_temp_dir("checked-publication");
    fs::create_dir(&path).unwrap();
    path
}

fn candidate(path: &str) -> Vec<SyntaxInput> {
    let profile = crate::profiles::built_in_profiles()
        .into_iter()
        .find(|p| p.language == "rust")
        .unwrap();
    vec![SyntaxInput {
        path: path.into(),
        source: "struct Next;".into(),
        profile,
        fingerprint: [7; 32],
    }]
}

fn publish(dir: &Path, path: &str, direct: bool) -> SyntaxRefresh {
    Writer::acquire(dir)
        .unwrap()
        .publish_checked(candidate(path), direct, || Ok(()))
        .unwrap()
}

#[test]
fn rejected_validation_preserves_previous_even_on_noop() {
    for direct in [false, true] {
        let dir = root();
        let old = publish(&dir, "old.rs", direct);
        for path in ["old.rs", "new.rs"] {
            let result =
                Writer::acquire(&dir)
                    .unwrap()
                    .publish_checked(candidate(path), direct, || {
                        Err(std::io::Error::other("source changed").into())
                    });
            assert!(matches!(result, Err(NativeError::Io(e)) if e.to_string() == "source changed"));
            assert_eq!(
                SyntaxSnapshot::open(&dir).unwrap().generation(),
                old.generation
            );
        }
        assert!(publish(&dir, "new.rs", direct).published);
    }
}

#[test]
fn stale_base_during_collection_cannot_be_overwritten() {
    let dir = root();
    publish(&dir, "old.rs", false);
    let writer = Writer::acquire(&dir).unwrap();
    fs::remove_file(dir.join("active")).unwrap();
    assert!(writer
        .publish_checked(candidate("new.rs"), false, || Ok(()))
        .is_err());
    assert!(!dir.join("active").exists());
}

#[test]
fn unknown_journal_blocks_publication_and_is_preserved() {
    let dir = root();
    let journal = dir.join("publication");
    fs::write(&journal, b"unknown").unwrap();
    let result = Writer::acquire(&dir)
        .unwrap()
        .publish_checked(candidate("new.rs"), true, || Ok(()));
    assert!(result.is_err());
    assert_eq!(fs::read(journal).unwrap(), b"unknown");
    assert!(!dir.join("active").exists());
}

#[test]
fn committed_restart_finishes_successor_and_retains_old_reader() {
    let dir = root();
    publish(&dir, "old.rs", true);
    let reader = SyntaxSnapshot::open(&dir).unwrap();
    let journal = dir.join("publication");
    let mut pending = vec![];
    let next = Writer::acquire(&dir)
        .unwrap()
        .publish_checked(candidate("new.rs"), true, || {
            pending = fs::read(&journal)?;
            Ok(())
        })
        .unwrap();
    // Reproduce the on-disk state after durable pointer replacement but before cleanup.
    fs::write(&journal, pending).unwrap();
    let retry = publish(&dir, "new.rs", true);
    assert!(!retry.published);
    assert_eq!(retry.generation, next.generation);
    assert!(!journal.exists());
    assert!(reader.tree("old.rs").is_ok());
    let current = SyntaxSnapshot::open(&dir).unwrap();
    assert!(current.tree("new.rs").is_ok());
    assert!(current.tree("old.rs").is_err());
}

#[test]
fn substituted_journal_aborts_commit_and_evidence_is_preserved() {
    let dir = root();
    let previous = publish(&dir, "old.rs", true);
    let path = dir.join("publication");
    let result = Writer::acquire(&dir)
        .unwrap()
        .publish_checked(candidate("new.rs"), true, || {
            fs::write(&path, b"replacement")?;
            Ok(())
        });
    assert!(result.is_err());
    assert_eq!(fs::read(path).unwrap(), b"replacement");
    assert_eq!(
        SyntaxSnapshot::open(&dir).unwrap().generation(),
        previous.generation
    );
}

fn interrupted(dir: &Path) -> Vec<u8> {
    let result = Writer::acquire(dir)
        .unwrap()
        .publish_checked(candidate("new.rs"), true, || {
            Err(std::io::Error::from(std::io::ErrorKind::StorageFull).into())
        });
    assert!(
        matches!(result, Err(NativeError::Io(e)) if e.kind() == std::io::ErrorKind::StorageFull)
    );
    assert!(!dir.join("active").exists());
    fs::read(dir.join("publication")).unwrap()
}

fn assert_retry_blocked(dir: &Path, direct: bool, pending: &[u8]) {
    let retry = Writer::acquire(dir)
        .unwrap()
        .publish_checked(candidate("new.rs"), direct, || Ok(()));
    assert!(retry.is_err());
    assert_eq!(fs::read(dir.join("publication")).unwrap(), pending);
    assert!(!dir.join("active").exists());
}

#[test]
fn interrupted_first_publish_retries_but_foreign_journal_cannot_be_replayed() {
    let dir = root();
    let other = root();
    let pending = interrupted(&dir);
    for entry in fs::read_dir(&dir).unwrap().flatten() {
        fs::copy(entry.path(), other.join(entry.file_name())).unwrap();
    }
    for (target, direct) in [(&other, true), (&dir, false)] {
        assert_retry_blocked(target, direct, &pending);
    }
    assert!(publish(&dir, "new.rs", true).published);
    assert!(!dir.join("publication").exists());
}

#[test]
fn changed_base_at_commit_rejects_candidate_and_blocks_ambiguous_recovery() {
    let dir = root();
    publish(&dir, "old.rs", true);
    let active = dir.join("active");
    let previous = fs::read(&active).unwrap();
    let pending = dir.join("publication");
    let result = Writer::acquire(&dir)
        .unwrap()
        .publish_checked(candidate("new.rs"), true, || {
            fs::remove_file(&active)?;
            Ok(())
        });
    assert!(result.is_err());
    assert_retry_blocked(&dir, true, &fs::read(&pending).unwrap());
    fs::write(&active, previous).unwrap();
    assert!(publish(&dir, "new.rs", true).published);
}

#[test]
fn interrupted_recovery_verifies_receipts_before_consuming_journal() {
    let dir = root();
    let pending = interrupted(&dir);
    let frame = fs::read_dir(&dir)
        .unwrap()
        .flatten()
        .find(|e| e.file_name().to_string_lossy().starts_with("tree-"))
        .unwrap()
        .path();
    fs::write(&frame, b"damaged").unwrap();
    assert_retry_blocked(&dir, true, &pending);
    assert_eq!(fs::read(frame).unwrap(), b"damaged");
}

#[test]
fn missing_staged_inventory_cannot_displace_good_generation() {
    for direct in [true, false] {
        let dir = root();
        let old = publish(&dir, "old.rs", direct);
        let before: Vec<_> = fs::read_dir(&dir)
            .unwrap()
            .map(|e| e.unwrap().path())
            .collect();
        let result =
            Writer::acquire(&dir)
                .unwrap()
                .publish_checked(candidate("new.rs"), direct, || {
                    remove_new_inventory(&dir, &before)
                });
        assert!(result.is_err());
        assert_eq!(
            SyntaxSnapshot::open(&dir).unwrap().generation(),
            old.generation
        );
        assert!(publish(&dir, "new.rs", direct).published);
        assert!(!dir.join("publication").exists());
    }
}

fn remove_new_inventory(dir: &Path, before: &[PathBuf]) -> Result<()> {
    for item in fs::read_dir(dir)? {
        let path = item?.path();
        if !before.contains(&path)
            && path
                .file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("generation")
        {
            fs::remove_file(path)?;
        }
    }
    Ok(())
}

#[test]
fn cleanup_probe_never_creates_a_writer_lock() {
    let repo = crate::test_paths::unique_temp_dir("cleanup-probe");
    let syntax = repo.join(".codebaseGraph/syntax-v6");
    assert!(!super::ready_for_cleanup(&syntax));
    assert!(!syntax.exists());
    std::fs::create_dir_all(&syntax).unwrap();
    assert!(!super::ready_for_cleanup(&syntax));
    assert_eq!(std::fs::read_dir(&syntax).unwrap().count(), 0);
}
