use super::lease::coordination::read_coordination_header;
use super::{
    open_fixed_control, open_locked, read_fixed_control, try_open_existing_locked,
    FixedControlError, FixedControlKind, FixedControlProblem, FixedControlScratch, FixedFileStamp,
    FixedLockedFile, LockMode, COORDINATION_HEADER_BYTES,
};
use crate::storage::maintenance::collection::budget::CleanupMemory;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;

#[test]
fn dc_control_scratch_uses_small_worker_frame_and_retains_reserved_path_storage() {
    // Exercise the shipping worker's stack limit, including the 64 KiB
    // native Windows path buffer, without constructing it on that stack.
    std::thread::Builder::new()
        .stack_size(256 * 1024)
        .spawn(|| {
            assert!(std::mem::size_of::<FixedControlScratch>() <= 64);
            let memory = CleanupMemory::new(128 * 1024).unwrap();
            let before = memory.used();
            let charge = FixedControlScratch::required_bytes();
            let mut scratch = FixedControlScratch::new(memory.reserve(charge).unwrap()).unwrap();
            assert_eq!(memory.used(), before + charge);
            assert!(scratch.path.iter().all(|unit| *unit == 0));
            let last = scratch.path.len() - 1;
            scratch.path[last] = 1;
            assert_eq!(scratch.path[last], 1);
            drop(scratch);
            assert_eq!(memory.used(), before);
            assert!(FixedControlScratch::new(memory.reserve(charge - 1).unwrap()).is_err());
            assert_eq!(memory.used(), before);
        })
        .unwrap()
        .join()
        .unwrap();
}

struct Fixture {
    root: PathBuf,
    memory: CleanupMemory,
}
impl Fixture {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!(
            "fixed-control-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&root).unwrap();
        Self {
            root,
            memory: CleanupMemory::new(1024 * 1024).unwrap(),
        }
    }
    fn scratch(&self) -> FixedControlScratch {
        FixedControlScratch::new(
            self.memory
                .reserve(FixedControlScratch::required_bytes())
                .unwrap(),
        )
        .unwrap()
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

#[test]
fn retained_companion_is_held_for_the_owner_lifetime() {
    let fixture = Fixture::new();
    let companion_path = fixture.root.join("companion.lock");
    let mut owner = open_locked(fixture.root.join("owner.lock"), LockMode::Exclusive).unwrap();
    owner.retain(open_locked(&companion_path, LockMode::Exclusive).unwrap());

    assert!(
        try_open_existing_locked(&companion_path, LockMode::Exclusive)
            .unwrap()
            .is_none()
    );
    drop(owner);
    assert!(
        try_open_existing_locked(&companion_path, LockMode::Exclusive)
            .unwrap()
            .is_some()
    );
}

#[test]
fn dc_coordination_nonce_initializes_only_exclusive_empty_creation_and_is_immutable() {
    let f = Fixture::new();
    let path = f.root.join("nonce-lock");
    let shared = open_locked(&path, LockMode::Shared).unwrap();
    assert!(shared.initialize_creation_incarnation([1; 32]).is_err());
    assert!(fs::read(&path).unwrap().is_empty());
    drop(shared);
    let exclusive = open_locked(&path, LockMode::Exclusive).unwrap();
    exclusive.initialize_creation_incarnation([1; 32]).unwrap();
    let mut before = [0; COORDINATION_HEADER_BYTES];
    assert!(read_coordination_header(exclusive.file.as_ref().unwrap(), &mut before).unwrap());
    assert_eq!(exclusive.coordination_incarnation().unwrap(), Some([1; 32]));
    assert!(exclusive.initialize_creation_incarnation([2; 32]).is_err());
    let mut after = [0; COORDINATION_HEADER_BYTES];
    assert!(read_coordination_header(exclusive.file.as_ref().unwrap(), &mut after).unwrap());
    assert_eq!(after, before);
    let shared = exclusive.share_after_creation().unwrap();
    assert!(try_open_existing_locked(&path, LockMode::Shared)
        .unwrap()
        .is_some());
    assert_eq!(shared.coordination_incarnation().unwrap(), Some([1; 32]));
}

#[test]
fn dc_fixed_stamp_open_read_and_recheck_are_noncreating_and_bounded() {
    let f = Fixture::new();
    let mut scratch = f.scratch();
    let missing = f.root.join("missing");
    match open_fixed_control(&missing, FixedControlKind::File, true, &mut scratch) {
        Err(FixedControlError::Io(error)) => {
            assert_eq!(error.kind(), std::io::ErrorKind::NotFound)
        }
        other => panic!("expected typed NotFound, got {other:?}"),
    }
    assert!(!missing.exists());
    let path = f.root.join("control");
    fs::write(&path, b"four").unwrap();
    let mut file = open_fixed_control(&path, FixedControlKind::File, false, &mut scratch).unwrap();
    let stamp = FixedFileStamp::capture(&file, FixedControlKind::File).unwrap();
    let mut bytes = f.memory.reserve(4).unwrap().bytes(4).unwrap();
    assert_eq!(
        read_fixed_control(&mut file, &stamp, &mut bytes).unwrap(),
        4
    );
    assert_eq!(bytes.as_slice(), b"four");
    let mut too_small = f.memory.reserve(3).unwrap().bytes(3).unwrap();
    assert!(matches!(
        read_fixed_control(&mut file, &stamp, &mut too_small),
        Err(FixedControlError::Invalid(FixedControlProblem::Oversized))
    ));
    assert_eq!(fs::read(&path).unwrap(), b"four");
    assert_eq!(fs::read_dir(&f.root).unwrap().count(), 1);
}

#[test]
fn dc_fixed_stamp_rejects_in_place_change_and_new_public_incarnation() {
    let f = Fixture::new();
    let path = f.root.join("control");
    fs::write(&path, b"before").unwrap();
    let mut scratch = f.scratch();
    let file = open_fixed_control(&path, FixedControlKind::File, false, &mut scratch).unwrap();
    let stamp = FixedFileStamp::capture(&file, FixedControlKind::File).unwrap();
    let mut writer = OpenOptions::new().write(true).open(&path).unwrap();
    writer.write_all(b"longer-after").unwrap();
    writer.sync_all().unwrap();
    assert!(stamp.recheck(&file).is_err());
    fs::rename(&path, f.root.join("old-control")).unwrap();
    fs::write(&path, b"replacement").unwrap();
    let current = open_fixed_control(&path, FixedControlKind::File, false, &mut scratch).unwrap();
    assert_ne!(
        stamp.identity(),
        FixedFileStamp::capture(&current, FixedControlKind::File)
            .unwrap()
            .identity()
    );
    assert!(stamp.recheck(&current).is_err());
}

#[cfg(unix)]
#[test]
fn dc_fixed_stamp_rejects_symlinks_hardlinks_and_nonregular_controls() {
    let f = Fixture::new();
    let path = f.root.join("control");
    fs::write(&path, b"data").unwrap();
    let alias = f.root.join("alias");
    std::os::unix::fs::symlink(&path, &alias).unwrap();
    let mut scratch = f.scratch();
    assert!(matches!(
        open_fixed_control(&alias, FixedControlKind::File, false, &mut scratch),
        Err(FixedControlError::Invalid(FixedControlProblem::Aliased))
    ));
    fs::remove_file(&alias).unwrap();
    fs::hard_link(&path, &alias).unwrap();
    assert!(matches!(
        open_fixed_control(&path, FixedControlKind::File, false, &mut scratch),
        Err(FixedControlError::Invalid(FixedControlProblem::Aliased))
    ));
    assert!(matches!(
        open_fixed_control(&f.root, FixedControlKind::File, false, &mut scratch),
        Err(FixedControlError::Invalid(FixedControlProblem::WrongKind))
    ));
}

#[test]
fn dc_fixed_stamp_same_length_write_with_restored_mtime_stays_changed() {
    let f = Fixture::new();
    let path = f.root.join("control");
    fs::write(&path, b"before").unwrap();
    let mut scratch = f.scratch();
    let file = open_fixed_control(&path, FixedControlKind::File, false, &mut scratch).unwrap();
    let stamp = FixedFileStamp::capture(&file, FixedControlKind::File).unwrap();
    let modified = file.metadata().unwrap().modified().unwrap();
    std::thread::sleep(std::time::Duration::from_millis(2));
    let mut writer = OpenOptions::new().write(true).open(&path).unwrap();
    writer.write_all(b"after!").unwrap();
    writer.sync_all().unwrap();
    writer
        .set_times(std::fs::FileTimes::new().set_modified(modified))
        .unwrap();
    let changed = FixedFileStamp::capture(&file, FixedControlKind::File).unwrap();
    assert_eq!(stamp.len(), changed.len());
    assert_eq!(stamp.modified, changed.modified);
    assert_ne!(stamp.changed, changed.changed);
    assert!(stamp.recheck(&file).is_err());
}

#[test]
fn dc_fixed_stamp_scratch_uses_shared_reservation_and_releases_it() {
    let memory = CleanupMemory::new(FixedControlScratch::required_bytes() + 128).unwrap();
    let initial = memory.used();
    let scratch = FixedControlScratch::new(
        memory
            .reserve(FixedControlScratch::required_bytes())
            .unwrap(),
    )
    .unwrap();
    assert!(memory
        .reserve(FixedControlScratch::required_bytes())
        .is_err());
    drop(scratch);
    assert_eq!(memory.used(), initial);
    match FixedControlScratch::new(memory.reserve(1).unwrap()) {
        Err(FixedControlError::Resource(limit)) => assert_eq!(
            limit,
            crate::storage::maintenance::collection::budget::ResourceLimit::CeilingExceeded
        ),
        _ => panic!("expected typed scratch resource limit"),
    }
    assert_eq!(memory.used(), initial);
}

#[test]
fn dc_fixed_stamp_facts_cross_threads_but_actual_authority_cannot() {
    fn send_sync<T: Send + Sync>() {}
    send_sync::<FixedFileStamp>();
    send_sync::<FixedControlScratch>();
    trait AmbiguousIfSend<A> {
        fn check() {}
    }
    impl<T: ?Sized> AmbiguousIfSend<()> for T {}
    impl<T: ?Sized + Send> AmbiguousIfSend<u8> for T {}
    let _ = <FixedLockedFile as AmbiguousIfSend<_>>::check;
    trait AmbiguousIfSync<A> {
        fn check() {}
    }
    impl<T: ?Sized> AmbiguousIfSync<()> for T {}
    impl<T: ?Sized + Sync> AmbiguousIfSync<u8> for T {}
    let _ = <FixedLockedFile as AmbiguousIfSync<_>>::check;
}

#[test]
fn dc_fixed_stamp_path_free_lock_release_and_identity_composition() {
    let f = Fixture::new();
    let path = f.root.join("control");
    fs::write(&path, b"").unwrap();
    let mut scratch = f.scratch();
    let file = open_fixed_control(&path, FixedControlKind::File, true, &mut scratch).unwrap();
    let owned = FixedLockedFile::try_lock(file, LockMode::Exclusive)
        .unwrap()
        .unwrap();
    assert_eq!(owned.mode(), LockMode::Exclusive);
    assert!(try_open_existing_locked(&path, LockMode::Exclusive)
        .unwrap()
        .is_none());
    drop(owned);
    let caller = try_open_existing_locked(&path, LockMode::Exclusive)
        .unwrap()
        .unwrap();
    let current = open_fixed_control(&path, FixedControlKind::File, false, &mut scratch).unwrap();
    let stamp = FixedFileStamp::capture(&current, FixedControlKind::File).unwrap();
    assert!(caller
        .matches_fixed_current(&stamp, LockMode::Exclusive)
        .unwrap());
    assert!(!caller
        .matches_fixed_current(&stamp, LockMode::Shared)
        .unwrap());
}

#[test]
fn native_acquisition_distinguishes_contention_from_io_failure() {
    use super::native_lock::{acquire, try_acquire, LockAttempt};
    let fixture = Fixture::new();
    let path = fixture.root.join("attempt");
    let owner = fs::File::create_new(&path).unwrap();
    let other = OpenOptions::new()
        .read(true)
        .write(true)
        .open(&path)
        .unwrap();
    acquire(&owner, LockMode::Shared).unwrap();
    assert_eq!(
        try_acquire(&other, LockMode::Exclusive).unwrap(),
        LockAttempt::Contended
    );
    assert_eq!(
        try_acquire(&other, LockMode::Shared).unwrap(),
        LockAttempt::Acquired
    );
    drop(other);
    drop(owner);
    assert!(try_open_existing_locked(&path, LockMode::Exclusive)
        .unwrap()
        .is_some());
}

#[test]
fn native_acquisition_preserves_non_contention_errors() {
    use super::native_lock::{classify, LockAttempt};
    use std::io::ErrorKind;
    assert_eq!(
        classify(Err(ErrorKind::WouldBlock.into())).unwrap(),
        LockAttempt::Contended
    );
    for kind in [
        ErrorKind::PermissionDenied,
        ErrorKind::InvalidInput,
        ErrorKind::NotFound,
    ] {
        assert_eq!(classify(Err(kind.into())).unwrap_err().kind(), kind);
    }
}

#[test]
fn native_creation_and_release_do_not_leave_a_lock_layer() {
    use super::native_lock::{acquire, release, share_after_creation};
    let fixture = Fixture::new();
    let path = fixture.root.join("creation");
    let file = fs::File::create_new(&path).unwrap();
    acquire(&file, LockMode::Exclusive).unwrap();
    assert_eq!(share_after_creation(&file).unwrap(), LockMode::Shared);
    let available = |mode| try_open_existing_locked(&path, mode).unwrap().is_some();
    assert!(available(LockMode::Shared));
    assert!(!available(LockMode::Exclusive));
    release(&file).unwrap();
    assert!(available(LockMode::Exclusive));
}

#[test]
fn fresh_creation_rejects_a_replaced_entry() {
    let fixture = Fixture::new();
    let path = fixture.root.join("creation");
    let lock = open_locked(&path, LockMode::Exclusive).unwrap();
    lock.initialize_creation_incarnation([5; 32]).unwrap();
    fs::rename(&path, fixture.root.join("original")).unwrap();
    fs::write(&path, b"replacement").unwrap();
    let error = lock.share_after_creation().unwrap_err();
    assert!(error.to_string().contains("coordination_creation_changed"));
    assert_eq!(fs::read(path).unwrap(), b"replacement");
}
