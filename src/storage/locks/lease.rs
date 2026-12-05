pub(super) mod coordination;

#[cfg(test)]
use self::coordination::{read_coordination_header, COORDINATION_HEADER_BYTES};
use super::fixed::{FixedControlError, FixedControlKind, FixedFileStamp};
use super::identity::{
    file_identity, file_link_count, path_identity, regular_unaliased, FileIdentity,
};
use super::rooted::RootedDirectory;
use crate::error::NativeError;
use fs2::{lock_contended_error, FileExt};
use std::fs::{self, File, OpenOptions};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LockMode {
    Shared,
    Exclusive,
}

#[derive(Debug)]
pub(crate) struct LockedFile {
    path: PathBuf,
    pub(super) file: Option<File>,
    mode: LockMode,
    companions: Vec<LockedFile>,
}

impl LockedFile {
    /// Verify actual held ownership, including lock inode replacement. Labels
    /// and paths supplied by callers never constitute ownership on their own.
    pub(crate) fn verifies(&self, path: &Path, mode: LockMode) -> Result<bool, NativeError> {
        let Some(file) = &self.file else {
            return Ok(false);
        };
        Ok(self.path == path
            && self.mode == mode
            && file_identity(file)? == path_identity(path)?
            && file_link_count(file)? == 1
            && regular_unaliased(path)?)
    }

    pub(crate) fn path(&self) -> &Path {
        &self.path
    }

    pub(crate) fn mode(&self) -> LockMode {
        self.mode
    }
    pub(crate) fn is_current(&self) -> Result<bool, NativeError> {
        self.verifies(&self.path, self.mode)
    }
    pub(crate) fn retain(&mut self, companion: LockedFile) {
        self.companions.push(companion);
    }

    pub(crate) fn identity(&self) -> Result<FileIdentity, NativeError> {
        file_identity(
            self.file
                .as_ref()
                .ok_or_else(|| NativeError::InvalidInput("released lock".into()))?,
        )
    }

    pub(crate) fn relock_shared(mut self) -> Result<Self, NativeError> {
        let file = self.file.as_ref().ok_or_else(|| {
            NativeError::InvalidInput(format!(
                "lock {} has already been released",
                self.path.display()
            ))
        })?;
        FileExt::lock_shared(file)?;
        self.mode = LockMode::Shared;
        Ok(self)
    }
}

impl Drop for LockedFile {
    fn drop(&mut self) {
        if let Some(file) = self.file.take() {
            let _ = FileExt::unlock(&file);
        }
    }
}

pub(crate) type WriterLease = LockedFile;
pub(crate) type StateLease = LockedFile;
pub(crate) type RunLease = LockedFile;
pub(crate) type RefreshLease = LockedFile;
pub(crate) type WorkerLease = LockedFile;
pub(crate) type CoordinatorLease = LockedFile;

#[derive(Clone, Copy)]
enum OpenPolicy {
    CreateParents,
    CreateFile,
    ExistingReadWrite,
    ExistingReadOnly,
}

#[derive(Clone, Copy)]
enum LockWait {
    Blocking,
    Nonblocking,
}

pub(crate) fn open_locked(
    path: impl AsRef<Path>,
    mode: LockMode,
) -> Result<LockedFile, NativeError> {
    open_locked_inner(
        path.as_ref(),
        mode,
        LockWait::Blocking,
        OpenPolicy::CreateParents,
    )
}

pub(crate) fn try_open_locked(
    path: impl AsRef<Path>,
    mode: LockMode,
) -> Result<Option<LockedFile>, NativeError> {
    try_open_locked_inner(path.as_ref(), mode, OpenPolicy::CreateParents)
}

pub(crate) fn try_open_locked_in_existing_parent(
    path: impl AsRef<Path>,
    mode: LockMode,
) -> Result<Option<LockedFile>, NativeError> {
    try_open_locked_inner(path.as_ref(), mode, OpenPolicy::CreateFile)
}

/// Pure observation: never creates a missing parent or file.
pub(crate) fn try_open_existing_locked(
    path: &Path,
    mode: LockMode,
) -> Result<Option<LockedFile>, NativeError> {
    try_open_locked_inner(path, mode, OpenPolicy::ExistingReadWrite)
}

pub(crate) fn try_open_existing_shared_coordination(
    path: &Path,
) -> Result<Option<LockedFile>, NativeError> {
    try_open_locked_inner(path, LockMode::Shared, OpenPolicy::ExistingReadOnly)
}

pub(crate) fn open_existing_shared_coordination(path: &Path) -> Result<LockedFile, NativeError> {
    open_locked_inner(
        path,
        LockMode::Shared,
        LockWait::Blocking,
        OpenPolicy::ExistingReadOnly,
    )
}

pub(crate) fn open_existing_exclusive(path: &Path) -> Result<LockedFile, NativeError> {
    open_locked_inner(
        path,
        LockMode::Exclusive,
        LockWait::Blocking,
        OpenPolicy::ExistingReadWrite,
    )
}

/// Existing readable shared coordination requires no write permission. Create
/// normally only when absent, never recreate a detached parent. A competing
/// creator may publish a read-only file before our create/open; retry that
/// existing file read-only instead of imposing unrelated write permission.
pub(crate) fn open_shared_coordination(path: &Path) -> Result<LockedFile, NativeError> {
    match open_existing_shared_coordination(path) {
        Ok(lease) => Ok(lease),
        Err(NativeError::Io(error)) if error.kind() == std::io::ErrorKind::NotFound => {
            match open_locked_inner(
                path,
                LockMode::Shared,
                LockWait::Blocking,
                OpenPolicy::CreateFile,
            ) {
                Ok(lease) => Ok(lease),
                Err(create_error) => open_existing_shared_coordination(path).or(Err(create_error)),
            }
        }
        Err(error) => Err(error),
    }
}

fn try_open_locked_inner(
    path: &Path,
    mode: LockMode,
    policy: OpenPolicy,
) -> Result<Option<LockedFile>, NativeError> {
    match open_locked_inner(path, mode, LockWait::Nonblocking, policy) {
        Ok(locked) => Ok(Some(locked)),
        Err(NativeError::Io(error)) if is_lock_contended(&error) => Ok(None),
        Err(other) => Err(other),
    }
}

pub(crate) fn is_lock_contended(error: &std::io::Error) -> bool {
    let expected = lock_contended_error();
    error.kind() == std::io::ErrorKind::WouldBlock
        || (error.raw_os_error().is_some() && error.raw_os_error() == expected.raw_os_error())
}

fn open_locked_inner(
    path: &Path,
    mode: LockMode,
    wait: LockWait,
    policy: OpenPolicy,
) -> Result<LockedFile, NativeError> {
    let create_file = matches!(policy, OpenPolicy::CreateParents | OpenPolicy::CreateFile);
    if let Some(parent) = path.parent() {
        if matches!(policy, OpenPolicy::CreateParents) {
            fs::create_dir_all(parent)?;
        }
        let parent_metadata = fs::symlink_metadata(parent)?;
        if parent_metadata.file_type().is_symlink() || !parent_metadata.is_dir() {
            return Err(NativeError::InvalidInput(format!(
                "lock parent must be a real directory: {}",
                parent.display()
            )));
        }
    }
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    let parent_identity = path_identity(parent)?;
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => Some(metadata),
        Err(error) if create_file && error.kind() == std::io::ErrorKind::NotFound => None,
        Err(error) => return Err(error.into()),
    };
    if metadata.is_some_and(|metadata| metadata.file_type().is_symlink() || !metadata.is_file()) {
        return Err(NativeError::InvalidInput(format!(
            "lock path must be a real file: {}",
            path.display()
        )));
    }
    let file = OpenOptions::new()
        .create(create_file)
        .read(true)
        .write(!matches!(policy, OpenPolicy::ExistingReadOnly))
        .truncate(false)
        .open(path)?;
    if file_link_count(&file)? != 1 || file_identity(&file)? != path_identity(path)? {
        return Err(NativeError::InvalidInput(format!(
            "lock_identity_ambiguous: {}",
            path.display()
        )));
    }
    #[cfg(test)]
    BEFORE_LOCK_HOOK.with(|hook| {
        if let Some(hook) = hook.borrow_mut().take() {
            hook();
        }
    });
    match (mode, wait) {
        (LockMode::Shared, LockWait::Blocking) => FileExt::lock_shared(&file)?,
        (LockMode::Exclusive, LockWait::Blocking) => FileExt::lock_exclusive(&file)?,
        (LockMode::Shared, LockWait::Nonblocking) => FileExt::try_lock_shared(&file)?,
        (LockMode::Exclusive, LockWait::Nonblocking) => FileExt::try_lock_exclusive(&file)?,
    }
    if parent_identity != path_identity(parent)?
        || file_identity(&file)? != path_identity(path)?
        || file_link_count(&file)? != 1
        || !regular_unaliased(path)?
    {
        return Err(NativeError::InvalidInput(format!(
            "lock_identity_changed: {}",
            path.display()
        )));
    }
    Ok(LockedFile {
        path: path.to_path_buf(),
        file: Some(file),
        mode,
        companions: Vec::new(),
    })
}

/// Genuine namespace creation, used by owned workspace factories. Existing
/// coordination names are never adopted merely because their file is empty.
pub(crate) fn create_new_coordination_in(
    root: &RootedDirectory,
    name: &[u8],
    path: &Path,
) -> Result<LockedFile, NativeError> {
    if path.file_name().map(|n| n.as_encoded_bytes()) != Some(name)
        || path.parent().map(path_identity).transpose()? != Some(root.identity())
    {
        return Err(NativeError::InvalidInput(
            "fresh coordination parent mismatch".into(),
        ));
    }
    let file = root.create_new(name)?;
    FileExt::lock_exclusive(&file)?;
    let lock = LockedFile {
        path: path.to_owned(),
        file: Some(file),
        mode: LockMode::Exclusive,
        companions: Vec::new(),
    };
    if !lock.is_current()? {
        return Err(NativeError::InvalidInput(
            "fresh coordination changed".into(),
        ));
    }
    Ok(lock)
}

impl LockedFile {
    /// Read through the ACTUAL lock-owning handle. Windows byte-range locks
    /// would reject reading the same file via a second handle while Exclusive.
    /// Expected bytes were encoded outside authority; no hashing occurs here.
    #[cfg(test)]
    pub(crate) fn matches_fixed_header(
        &self,
        expected: &[u8; COORDINATION_HEADER_BYTES],
    ) -> Result<bool, FixedControlError> {
        let Some(file) = self.file.as_ref() else {
            return Ok(false);
        };
        let stamp = FixedFileStamp::capture(file, FixedControlKind::File)?;
        let mut bytes = [0; COORDINATION_HEADER_BYTES];
        if !read_coordination_header(file, &mut bytes)? {
            return Ok(false);
        }
        stamp.recheck(file)?;
        Ok(bytes == *expected)
    }

    pub(crate) fn matches_fixed_current(
        &self,
        current: &FixedFileStamp,
        mode: LockMode,
    ) -> Result<bool, FixedControlError> {
        let Some(file) = self.file.as_ref() else {
            return Ok(false);
        };
        Ok(self.mode == mode
            && FixedFileStamp::capture(file, FixedControlKind::File)?.identity()
                == current.identity())
    }
}

#[cfg(test)]
thread_local! {
    static BEFORE_LOCK_HOOK: std::cell::RefCell<Option<Box<dyn FnOnce()>>> = const { std::cell::RefCell::new(None) };
}
#[cfg(test)]
pub(crate) fn before_lock_test_hook(hook: impl FnOnce() + 'static) {
    BEFORE_LOCK_HOOK.with(|slot| *slot.borrow_mut() = Some(Box::new(hook)));
}
