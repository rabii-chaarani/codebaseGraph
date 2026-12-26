use super::{created_file_nonce, replace_created_file_nonce, set_created_file_nonce};
#[cfg(windows)]
use super::{
    encode_coordination_incarnation, read_coordination_incarnation, FixedLockedFile, LockMode,
};
use super::{file_identity, file_link_count, path_identity, RootedDirectory};
#[cfg(windows)]
use fs2::FileExt;
use std::fs;
use std::path::PathBuf;

#[test]
fn metadata_validation_preserves_private_creator_sharing_and_identity() {
    let fixture = Fixture::new();
    let root = fixture.anchor();
    let path = fixture.root.join("private-output");
    let fresh = crate::process_lifecycle::FreshLifecycleFile::create(&path).unwrap();
    #[cfg(windows)]
    {
        let error = root.open_readonly_file(b"private-output").unwrap_err();
        assert_eq!(error.raw_os_error(), Some(32));
    }
    let metadata = root.open_metadata_file(b"private-output").unwrap();
    assert_eq!(
        file_identity(&metadata).unwrap(),
        file_identity(fresh.file()).unwrap()
    );
    assert_eq!(file_link_count(&metadata).unwrap(), 1);
    drop(metadata);
    drop(fresh);
    assert_eq!(
        root.open_readonly_file(b"private-output")
            .unwrap()
            .metadata()
            .unwrap()
            .len(),
        0
    );
}
#[test]
fn namespace_flush_accepts_an_existing_readonly_directory_anchor() {
    let fixture = Fixture::new();
    let id = path_identity(&fixture.root).unwrap();
    let root = RootedDirectory::open_readonly_root(&fixture.root, id).unwrap();
    let file = root.create_new(b"durable-entry").unwrap();
    file.sync_all().unwrap();
    root.sync_namespace().unwrap();
    assert_eq!(root.identity(), id);
}
#[cfg(any(target_os = "macos", windows))]
#[test]
fn nested_directory_scans_do_not_consume_the_outer_cursor() {
    let fixture = Fixture::new();
    let root = fixture.anchor();
    let mut expected = Vec::new();
    // Even minimum-sized native records cannot fit in one scratch buffer.
    for index in 0..160 {
        let name = format!("directory-{index:03}-{}", "x".repeat(64)).into_bytes();
        drop(root.create_directory(&name).unwrap());
        expected.push(name);
    }
    let mut all_entries = expected.clone();
    drop(root.create_new(b"regular-payload").unwrap());
    all_entries.push(b"regular-payload".to_vec());
    all_entries.sort();
    let mut baseline = Vec::new();
    root.visit_entries(&mut [0; 4096], &mut |name| {
        baseline.push(name.to_vec());
        Ok(())
    })
    .unwrap();
    baseline.sort();
    assert_eq!(baseline, all_entries);

    for directories_only in [false, true] {
        let mut outer = Vec::new();
        let mut visit = |name: &[u8]| {
            if directories_only && root.open_directory_readonly(name).is_err() {
                return Ok(());
            }
            let mut inner = Vec::new();
            root.visit_entries(&mut [0; 4096], &mut |entry| {
                inner.push(entry.to_vec());
                Ok(())
            })?;
            inner.sort();
            assert_eq!(inner, all_entries);
            outer.push(name.to_vec());
            Ok(())
        };
        if directories_only {
            root.visit_directories(&mut [0; 4096], &mut visit)
        } else {
            root.visit_entries(&mut [0; 4096], &mut visit)
        }
        .unwrap();
        outer.sort();
        assert_eq!(
            outer.as_slice(),
            if directories_only {
                &expected
            } else {
                &all_entries
            }
        );
    }
}
#[cfg(target_os = "macos")]
#[test]
fn interrupted_directory_scan_restarts_on_the_pinned_root_after_name_replacement() {
    let fixture = Fixture::new();
    let public = fixture.root.join("public");
    fs::create_dir(&public).unwrap();
    let root =
        RootedDirectory::open_readonly_root(&public, path_identity(&public).unwrap()).unwrap();
    let mut expected = Vec::new();
    for index in 0..160 {
        let name = format!("owned-{index:03}").into_bytes();
        drop(root.create_new(&name).unwrap());
        expected.push(name);
    }
    let mut visited = 0;
    let error = root
        .visit_entries(&mut [0; 4096], &mut |_| {
            visited += 1;
            Err(std::io::ErrorKind::Interrupted.into())
        })
        .unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::Interrupted);
    assert_eq!(visited, 1);
    fs::rename(&public, fixture.root.join("original")).unwrap();
    fs::create_dir(&public).unwrap();
    fs::write(public.join("foreign-sentinel"), b"foreign").unwrap();

    for _ in 0..2 {
        let mut seen = Vec::new();
        root.visit_entries(&mut [0; 4096], &mut |name| {
            seen.push(name.to_vec());
            Ok(())
        })
        .unwrap();
        seen.sort();
        assert_eq!(seen, expected);
    }
    assert_eq!(
        fs::read(public.join("foreign-sentinel")).unwrap(),
        b"foreign"
    );
}
#[cfg(windows)]
#[test]
fn metadata_nonce_remains_readable_under_an_exclusive_owner() {
    use std::io::Write;
    let fixture = Fixture::new();
    let root = fixture.anchor();
    let mut file = root.create_new(b"owner").unwrap();
    file.write_all(&encode_coordination_incarnation([7; 32]))
        .unwrap();
    set_created_file_nonce(&file, &[7; 32]).unwrap();
    let owner = FixedLockedFile::try_lock(file, LockMode::Exclusive)
        .unwrap()
        .unwrap();
    let reader = root.open_readonly_file(b"owner").unwrap();
    let error = std::os::windows::fs::FileExt::seek_read(&reader, &mut [0; 1], 0).unwrap_err();
    assert_eq!(error.raw_os_error(), Some(33));
    assert_eq!(
        read_coordination_incarnation(&reader).unwrap(),
        Some([7; 32])
    );
    assert!(FileExt::try_lock_shared(&reader).is_err());
    assert_eq!(owner.mode(), LockMode::Exclusive);
}
#[cfg(windows)]
#[test]
fn directory_queries_align_nested_byte_scratch_and_remove_pinned_empty_names() {
    let fixture = Fixture::new();
    let root = fixture.anchor();
    let child = root.create_directory(b"owned-empty").unwrap();
    let mut backing = [0; 4104];
    let offset = backing.as_ptr().align_offset(8) + 1;
    let scratch = (&mut backing[offset..offset + 4096]).try_into().unwrap();
    let mut seen = false;
    root.visit_entries(scratch, &mut |name| {
        seen |= name == b"owned-empty";
        Ok(())
    })
    .unwrap();
    assert!(seen);
    root.remove_empty_directory(b"owned-empty", child.identity())
        .unwrap();
    assert_eq!(
        root.open_directory_readonly(b"owned-empty")
            .err()
            .unwrap()
            .kind(),
        std::io::ErrorKind::NotFound
    );
}
pub(super) struct Fixture {
    root: PathBuf,
}
impl Fixture {
    pub(super) fn new() -> Self {
        let root = std::env::temp_dir().join(format!(
            "cleanup-rooted-{}",
            crate::storage::layout::generation::managed_generation_id()
        ));
        fs::create_dir(&root).unwrap();
        Self { root }
    }
    pub(super) fn anchor(&self) -> RootedDirectory {
        RootedDirectory::open(&self.root, path_identity(&self.root).unwrap()).unwrap()
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
#[test]
fn dc_nonce_promotion_requires_the_exact_existing_creation_tag() {
    let fixture = Fixture::new();
    let root = fixture.anchor();
    let mut file = root.create_new(b"source-state").unwrap();
    std::io::Write::write_all(&mut file, b"unchanged source payload").unwrap();
    let sample_nonce = || {
        let mut nonce = [0; 32];
        getrandom::fill(&mut nonce).unwrap();
        nonce
    };
    let original = sample_nonce();
    let promoted = sample_nonce();
    let mut wrong = original;
    wrong[0] ^= 1;
    assert!(replace_created_file_nonce(&file, &original, &promoted).is_err());
    assert_eq!(created_file_nonce(&file).unwrap(), None);
    set_created_file_nonce(&file, &original).unwrap();
    assert!(replace_created_file_nonce(&file, &wrong, &promoted).is_err());
    assert_eq!(created_file_nonce(&file).unwrap(), Some(original));
    replace_created_file_nonce(&file, &original, &promoted).unwrap();
    assert_eq!(created_file_nonce(&file).unwrap(), Some(promoted));
    assert_eq!(
        fs::read(fixture.root.join("source-state")).unwrap(),
        b"unchanged source payload"
    );
    assert!(replace_created_file_nonce(&file, &original, &wrong).is_err());
    assert_eq!(created_file_nonce(&file).unwrap(), Some(promoted));
}
#[test]
fn dc_directory_hints_keep_verified_directories_and_reject_file_aliases() {
    let fixture = Fixture::new();
    let root = fixture.anchor();
    for name in [b"first".as_slice(), b"second"] {
        root.create_directory(name).unwrap();
    }
    for index in 0..64 {
        root.create_new(format!("payload-{index}").as_bytes())
            .unwrap();
    }
    #[cfg(unix)]
    std::os::unix::fs::symlink(fixture.root.join("first"), fixture.root.join("alias")).unwrap();
    let mut scratch = [0; 4096];
    let mut actual = std::collections::BTreeSet::new();
    root.visit_directories(&mut scratch, &mut |name| {
        if root.open_directory_readonly(name).is_ok() {
            actual.insert(name.to_vec());
        }
        Ok(())
    })
    .unwrap();
    assert_eq!(
        actual,
        std::collections::BTreeSet::from([b"first".to_vec(), b"second".to_vec()])
    );
    // Directory enumeration resets its actual anchor rather than consuming
    // an external stream cursor or retaining a collection between calls.
    let mut repeated = std::collections::BTreeSet::new();
    root.visit_directories(&mut scratch, &mut |name| {
        if root.open_directory_readonly(name).is_ok() {
            repeated.insert(name.to_vec());
        }
        Ok(())
    })
    .unwrap();
    assert_eq!(actual, repeated);
}
#[cfg(unix)]
#[test]
fn dc_fifo_creation_pin_blocks_inode_aba_and_rejects_aliases() {
    use std::os::unix::fs::MetadataExt;
    let f = Fixture::new();
    let root = f.anchor();
    let registry = root.create_directory(b"registry").unwrap();
    let mut pin = [b'a'; 69];
    pin[..5].copy_from_slice(b"fifo-");
    let created = root.create_containment_fifo().unwrap();
    let id = file_identity(created.file()).unwrap();
    assert!(root.create_containment_fifo().is_err());
    root.pin_created_containment_fifo(&created, &registry, &pin)
        .unwrap();
    assert_eq!(created.file().metadata().unwrap().nlink(), 2);
    assert!(root.open_readonly_file(b"writers.fifo").is_err());
    assert!(registry.open_pinned_fifo(b"payload", id, 2).is_err());
    // A third foreign alias prevents any collector-class unlink.
    fs::hard_link(f.root.join("writers.fifo"), f.root.join("foreign")).unwrap();
    assert!(root.unlink_pinned_fifo(b"writers.fifo", id, 2).is_err());
    fs::remove_file(f.root.join("foreign")).unwrap();
    root.unlink_pinned_fifo(b"writers.fifo", id, 2).unwrap();
    drop(created);
    // Private pin survives public disappearance and keeps the old inode.
    let old = registry.open_pinned_fifo(&pin, id, 1).unwrap();
    let replacement = root.create_containment_fifo().unwrap();
    assert_ne!(file_identity(replacement.file()).unwrap(), id);
    assert!(root.unlink_pinned_fifo(b"writers.fifo", id, 1).is_err());
    assert!(root
        .open_pinned_fifo(
            b"writers.fifo",
            file_identity(replacement.file()).unwrap(),
            1
        )
        .is_ok());
    drop(old);
    registry.unlink_pinned_fifo(&pin, id, 1).unwrap();
    assert!(!f
        .root
        .join("registry")
        .join(std::str::from_utf8(&pin).unwrap())
        .exists());
}
#[cfg(unix)]
#[test]
fn dc_fifo_creation_pin_never_adopts_pin_collision_or_regular_file() {
    let f = Fixture::new();
    let root = f.anchor();
    let registry = root.create_directory(b"registry").unwrap();
    let mut pin = [b'b'; 69];
    pin[..5].copy_from_slice(b"fifo-");
    let collision = registry.create_new(&pin).unwrap();
    let collision_id = file_identity(&collision).unwrap();
    let created = root.create_containment_fifo().unwrap();
    assert!(root
        .pin_created_containment_fifo(&created, &registry, &pin)
        .is_err());
    assert_eq!(
        file_identity(&registry.open_readonly_file(&pin).unwrap()).unwrap(),
        collision_id
    );
    assert!(registry.open_pinned_fifo(&pin, collision_id, 1).is_err());
    assert!(registry.unlink_pinned_fifo(&pin, collision_id, 1).is_err());
    assert!(root
        .open_pinned_fifo(b"writers.fifo", file_identity(created.file()).unwrap(), 1)
        .is_ok());
}
#[test]
fn dc_rooted_namespace_no_replace_and_exact_empty_removal_preserve_foreign_entries() {
    use std::io::Write;
    let f = Fixture::new();
    let root = f.anchor();
    let temp = root.create_directory(b"temp-owned").unwrap();
    let mut payload = temp.create_new(b"partition.json").unwrap();
    payload.write_all(b"own payload").unwrap();
    payload.sync_all().unwrap();
    let payload_id = file_identity(&payload).unwrap();
    drop(payload);
    let mut foreign = root.create_new(b"canonical").unwrap();
    foreign.write_all(b"foreign canonical").unwrap();
    drop(foreign);
    assert!(root
        .rename_no_replace(
            b"temp-owned",
            &root,
            b"canonical",
            temp.identity(),
            crate::storage::locks::FixedControlKind::Directory
        )
        .is_err());
    assert_eq!(
        fs::read(f.root.join("canonical")).unwrap(),
        b"foreign canonical"
    );
    assert!(root
        .remove_empty_directory(b"temp-owned", temp.identity())
        .is_err());
    let sentinel = temp.create_new(b"unknown-sibling").unwrap();
    drop(sentinel);
    temp.unlink_file(b"partition.json", payload_id).unwrap();
    assert!(root
        .remove_empty_directory(b"temp-owned", temp.identity())
        .is_err());
    assert!(f.root.join("temp-owned/unknown-sibling").exists());
    let sentinel = temp.open_existing(b"unknown-sibling").unwrap();
    let sentinel_id = file_identity(&sentinel).unwrap();
    drop(sentinel);
    // Fixture teardown owns this sentinel; production never adopts unknowns.
    temp.unlink_file(b"unknown-sibling", sentinel_id).unwrap();
    drop(temp);
    let empty = root.open_directory(b"temp-owned").unwrap();
    let empty_id = empty.identity();
    drop(empty);
    root.remove_empty_directory(b"temp-owned", empty_id)
        .unwrap();
    assert!(!f.root.join("temp-owned").exists());
    // Also exercise actual directory publication, with only our exact
    // completed payload and every descendant handle closed beforehand.
    let ready = root.create_directory(b"owned-ready").unwrap();
    let mut file = ready.create_new(b"partition.json").unwrap();
    file.write_all(b"completed own leaf").unwrap();
    file.sync_all().unwrap();
    drop(file);
    let ready_id = ready.identity();
    drop(ready);
    root.rename_no_replace(
        b"owned-ready",
        &root,
        b"published-owned",
        ready_id,
        crate::storage::locks::FixedControlKind::Directory,
    )
    .unwrap();
    assert_eq!(
        path_identity(&f.root.join("published-owned")).unwrap(),
        ready_id
    );
    assert_eq!(
        fs::read(f.root.join("published-owned/partition.json")).unwrap(),
        b"completed own leaf"
    );
    assert!(!f.root.join("owned-ready").exists());
    assert_eq!(
        fs::read(f.root.join("canonical")).unwrap(),
        b"foreign canonical"
    );
}
#[test]
fn dc_rooted_file_rename_is_no_replace_and_checks_exact_source_identity() {
    use std::io::Write;
    let f = Fixture::new();
    let root = f.anchor();
    let mut source = root.create_new(b"new").unwrap();
    source.write_all(b"new bytes").unwrap();
    let id = file_identity(&source).unwrap();
    drop(source);
    let mut target = root.create_new(b"old").unwrap();
    target.write_all(b"old bytes").unwrap();
    let other_id = file_identity(&target).unwrap();
    drop(target);
    assert!(root
        .rename_no_replace(
            b"new",
            &root,
            b"old",
            id,
            crate::storage::locks::FixedControlKind::File
        )
        .is_err());
    assert_eq!(fs::read(f.root.join("old")).unwrap(), b"old bytes");
    assert!(root
        .rename_no_replace(
            b"new",
            &root,
            b"renamed",
            other_id,
            crate::storage::locks::FixedControlKind::File
        )
        .is_err());
    assert!(!f.root.join("renamed").exists());
    root.rename_no_replace(
        b"new",
        &root,
        b"renamed",
        id,
        crate::storage::locks::FixedControlKind::File,
    )
    .unwrap();
    assert_eq!(path_identity(&f.root.join("renamed")).unwrap(), id);
    assert!(root.unlink_file(b"renamed", other_id).is_err());
    assert_eq!(fs::read(f.root.join("renamed")).unwrap(), b"new bytes");
    root.unlink_file(b"renamed", id).unwrap();
}
#[test]
fn dc_rooted_component_validation_is_noncreating_and_accepts_exact_key64() {
    let f = Fixture::new();
    let root = f.anchor();
    for name in [
        b"".as_slice(),
        b".",
        b"..",
        b"../outside",
        b"a/b",
        b"a\\b",
        b"a:b",
        b"a\0b",
    ] {
        assert!(root.create_new(name).is_err());
        assert!(root.create_directory(name).is_err());
    }
    assert_eq!(fs::read_dir(&f.root).unwrap().count(), 0);
    let key = [b'a'; 64];
    drop(root.create_new(&key).unwrap());
    assert!(f.root.join("a".repeat(64)).is_file());
}
#[test]
fn dc_rooted_readonly_payload_access_needs_no_payload_write_permission() {
    let f = Fixture::new();
    let child = f.root.join("canonical");
    fs::create_dir(&child).unwrap();
    let target = child.join("readonly-payload");
    fs::write(&target, b"readable payload").unwrap();
    let original = fs::metadata(&target).unwrap().permissions();
    struct Restore {
        path: PathBuf,
        permissions: fs::Permissions,
    }
    impl Drop for Restore {
        fn drop(&mut self) {
            let _ = fs::set_permissions(&self.path, self.permissions.clone());
        }
    }
    let _restore = Restore {
        path: target.clone(),
        permissions: original.clone(),
    };
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&target, fs::Permissions::from_mode(0o444)).unwrap();
    }
    #[cfg(windows)]
    {
        let mut permissions = original.clone();
        permissions.set_readonly(true);
        fs::set_permissions(&target, permissions).unwrap();
    }
    let root =
        RootedDirectory::open_readonly_root(&f.root, path_identity(&f.root).unwrap()).unwrap();
    let canonical = root.open_directory_readonly(b"canonical").unwrap();
    let mut file = canonical.open_readonly_file(b"readonly-payload").unwrap();
    use std::io::Read;
    let mut bytes = [0; 16];
    file.read_exact(&mut bytes).unwrap();
    assert_eq!(&bytes, b"readable payload");
}

#[cfg(unix)]
#[test]
fn dc_rooted_operations_remain_on_actual_parent_after_public_name_substitution() {
    let f = Fixture::new();
    let public = f.root.join("public");
    fs::create_dir(&public).unwrap();
    let anchor = RootedDirectory::open(&public, path_identity(&public).unwrap()).unwrap();
    fs::rename(&public, f.root.join("old-owned")).unwrap();
    fs::create_dir(&public).unwrap();
    drop(anchor.create_new(b"created-on-original").unwrap());
    assert!(f.root.join("old-owned/created-on-original").is_file());
    assert!(!public.join("created-on-original").exists());
}
#[cfg(any(unix, windows))]
#[test]
fn dc_rooted_nonfollowing_open_rejects_symlinks_and_hardlinked_controls() {
    let f = Fixture::new();
    let root = f.anchor();
    let target = f.root.join("target");
    fs::write(&target, b"foreign target").unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(&target, f.root.join("alias")).unwrap();
    #[cfg(windows)]
    std::os::windows::fs::symlink_file(&target, f.root.join("alias")).unwrap();
    assert!(root.open_existing(b"alias").is_err());
    assert!(root.create_new(b"alias").is_err());
    fs::hard_link(&target, f.root.join("hardlink")).unwrap();
    assert!(root.open_existing(b"hardlink").is_err());
    assert_eq!(fs::read(target).unwrap(), b"foreign target");
}
