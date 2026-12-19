use super::super::lock_boundary::violates;

#[test]
fn rejects_native_access_in_shared_locks() {
    for source in [
        "#[cfg(any(windows, feature = \"x\"))] fn platform() {}",
        "#[cfg(target_arch = \"aarch64\")] fn only_arm() {}",
        "use std::os as native_os;",
        "use ::r#fs2::FileExt;",
        "if cfg!(target_os = \"macos\") {}",
        "#[cfg_attr(unix, inline)] fn f() {}",
        "use std::{os::windows::fs::FileExt};",
        "use fs2 as locks;",
        "use windows_sys::Win32;",
        "unsafe { libc::flock(fd, 0) };",
        "file.try_lock_exclusive()?",
        "FileExt::lock_shared(file)?",
        "file.unlock()?",
    ] {
        assert!(violates(source).unwrap(), "{source}");
    }
}

#[test]
fn allows_portable_lock_calls_comments_and_literals() {
    for source in [
        "#[cfg(test)] mod tests;",
        "native_lock::try_acquire(file, mode)?",
        "// use fs2::FileExt;\nlet message = \"cfg!(windows)\";",
        "match result { LockAttempt::Contended => None, _ => Some(file) }",
    ] {
        assert!(!violates(source).unwrap(), "{source}");
    }
    assert!(violates("fn broken(").is_err());
}

#[test]
fn allows_ordinary_identifiers_and_rejects_standard_file_lock_calls() {
    assert!(!violates("let windows = bytes.windows(2);").unwrap());
    assert!(violates("file.try_lock()?").unwrap());
    assert!(violates("use std::os::fd::AsRawFd;").unwrap());
}

#[test]
fn checks_shared_modules_only() {
    use super::super::lock_boundary::shared;
    use std::path::Path;
    assert!(shared(Path::new("src/storage/locks/lease/open/new.rs")));
    assert!(shared(Path::new("src/storage/direct/read.rs")));
    for path in [
        "locks/native_lock.rs",
        "locks/native_lock/windows.rs",
        "locks/lease/tests/native.rs",
        "locks/native_file/range/windows.rs",
    ] {
        assert!(!shared(&Path::new("src/storage").join(path)));
    }
}

#[test]
fn permits_the_fixed_lock_wrapper_definition() {
    assert!(
        !violates("fn try_lock(file: File) { native_lock::try_acquire(&file, mode) }").unwrap()
    );
}

#[test]
fn migrated_capabilities_have_portable_callers() {
    use std::path::Path;
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../src");
    for relative in [
        "db_writer/phase/command.rs",
        "db_writer/phase/launch.rs",
        "client_process/launch.rs",
        "client_config.rs",
        "client_config/paths.rs",
        "client_process/discovery.rs",
        "db_writer/access/path.rs",
        "db_writer/access/open.rs",
        "db_writer/extensions/environment.rs",
        "db_writer/extensions.rs",
        "db_writer/extensions/seed.rs",
        "db_writer/rss.rs",
        "process_lifecycle/launch.rs",
        "process_lifecycle/report.rs",
        "process_lifecycle/workdir.rs",
        "process_lifecycle/supervise.rs",
        "process_lifecycle/sample.rs",
        "storage/atomic/directory.rs",
        "storage/atomic/staged.rs",
        "storage/atomic/replace.rs",
        "storage/locks/native_file/range/read.rs",
        "storage/locks/lease/coordination/read/verify.rs",
        "storage/locks/native_file/range/write.rs",
        "storage/locks/identity/directory_error.rs",
        "storage/locks/identity/path.rs",
        "storage/locks/identity/regular.rs",
    ] {
        let source = std::fs::read_to_string(src.join(relative)).unwrap();
        assert!(!violates(&source).unwrap(), "{relative}");
    }
}
