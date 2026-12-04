mod open;

pub(crate) use open::{open_fixed_control, read_fixed_control};

#[cfg(test)]
use super::identity::file_identity;
use super::identity::FileIdentity;
use super::lease::coordination::{read_coordination_header, COORDINATION_HEADER_BYTES};
use super::lease::{is_lock_contended, LockMode};
use crate::storage::maintenance_budget;
use fs2::FileExt;
use std::fs::File;

/// Fixed facts only. Neither a stamp nor an open handle authorizes retirement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FixedControlKind {
    File,
    Directory,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FixedControlProblem {
    InvalidPath,
    PathTooLong,
    WrongKind,
    Aliased,
    Changed,
    Oversized,
    BufferTooSmall,
    InvalidRecord,
    EpochMismatch,
    EpochExhausted,
    GuardMismatch,
    Busy,
}
#[derive(Debug)]
pub(crate) enum FixedControlError {
    Io(std::io::Error),
    Invalid(FixedControlProblem),
    Resource(maintenance_budget::ResourceLimit),
    Grant(maintenance_budget::GrantExhausted),
}
impl std::fmt::Display for FixedControlError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(error) => std::fmt::Display::fmt(error, f),
            Self::Invalid(problem) => write!(f, "invalid cleanup control: {problem:?}"),
            Self::Resource(limit) => write!(f, "cleanup resource limit: {limit:?}"),
            Self::Grant(limit) => write!(f, "cleanup mutation allowance: {limit:?}"),
        }
    }
}
impl std::error::Error for FixedControlError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            _ => None,
        }
    }
}
impl From<std::io::Error> for FixedControlError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}
impl From<maintenance_budget::GrantExhausted> for FixedControlError {
    fn from(error: maintenance_budget::GrantExhausted) -> Self {
        Self::Grant(error)
    }
}

/// The caller reserves this fixed native-path/metadata floor in the SAME pool
/// as its preparation buffers, before constructing the scratch. No PathBuf,
/// CString, wide Vec, formatted path/error or growable collection is created.
pub(crate) struct FixedControlScratch {
    pub(super) path: maintenance_budget::MemoryBox<FixedControlPath>,
}
#[cfg(unix)]
type FixedControlPath = [u8; libc::PATH_MAX as usize];
#[cfg(windows)]
type FixedControlPath = [u16; 32768];
impl FixedControlScratch {
    pub(crate) fn required_bytes() -> usize {
        std::mem::size_of::<Self>() + std::mem::size_of::<FixedControlPath>() + 4096
    }
    pub(crate) fn new(
        reservation: maintenance_budget::MemoryReservation,
    ) -> Result<Self, FixedControlError> {
        if reservation.remaining() < Self::required_bytes() {
            return Err(FixedControlError::Resource(
                maintenance_budget::ResourceLimit::CeilingExceeded,
            ));
        }
        let mut path =
            maintenance_budget::MemoryBox::<FixedControlPath>::new_uninit_reserved(reservation)
                .map_err(FixedControlError::Resource)?;
        // SAFETY: the exact aligned allocation is uniquely owned, and every
        // element of either native character array accepts the all-zero value.
        // Initialize in place so Windows never copies a 64 KiB temporary.
        unsafe { path.as_mut_ptr().write_bytes(0, 1) };
        Ok(Self {
            // SAFETY: every element was initialized above; ownership transfers once.
            path: unsafe { path.assume_init() },
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct FixedFileStamp {
    identity: FileIdentity,
    kind: FixedControlKind,
    len: u64,
    links: u64,
    pub(super) modified: [i64; 2],
    pub(super) changed: [i64; 2],
}
impl FixedFileStamp {
    pub(crate) fn identity(&self) -> FileIdentity {
        self.identity
    }
    pub(crate) fn len(&self) -> u64 {
        self.len
    }
    pub(crate) fn capture(file: &File, kind: FixedControlKind) -> Result<Self, FixedControlError> {
        #[cfg(unix)]
        let stamp = {
            use std::os::unix::fs::MetadataExt;
            let m = file.metadata()?;
            let actual = if m.is_file() {
                FixedControlKind::File
            } else if m.is_dir() {
                FixedControlKind::Directory
            } else {
                return Err(FixedControlError::Invalid(FixedControlProblem::WrongKind));
            };
            Self {
                identity: FileIdentity::from_fixed_words(m.dev(), m.ino()),
                kind: actual,
                len: m.len(),
                links: m.nlink(),
                modified: [m.mtime(), m.mtime_nsec()],
                changed: [m.ctime(), m.ctime_nsec()],
            }
        };
        #[cfg(windows)]
        let stamp = {
            use std::os::windows::io::AsRawHandle;
            use windows_sys::Win32::Storage::FileSystem::{
                FileBasicInfo, GetFileInformationByHandle, GetFileInformationByHandleEx,
                GetFileType, BY_HANDLE_FILE_INFORMATION, FILE_ATTRIBUTE_DIRECTORY,
                FILE_ATTRIBUTE_REPARSE_POINT, FILE_BASIC_INFO, FILE_TYPE_DISK,
            };
            let handle = file.as_raw_handle();
            // SAFETY: File owns a live handle. Both output structs are native
            // POD, correctly aligned/sized, and read only after successful APIs.
            let mut info: BY_HANDLE_FILE_INFORMATION = unsafe { std::mem::zeroed() };
            let mut basic: FILE_BASIC_INFO = unsafe { std::mem::zeroed() };
            if unsafe { GetFileType(handle) } != FILE_TYPE_DISK {
                return Err(FixedControlError::Invalid(FixedControlProblem::WrongKind));
            }
            if unsafe { GetFileInformationByHandle(handle, &mut info) } == 0
                || unsafe {
                    GetFileInformationByHandleEx(
                        handle,
                        FileBasicInfo,
                        (&mut basic as *mut FILE_BASIC_INFO).cast(),
                        std::mem::size_of::<FILE_BASIC_INFO>() as u32,
                    )
                } == 0
            {
                return Err(std::io::Error::last_os_error().into());
            }
            if info.dwFileAttributes & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
                return Err(FixedControlError::Invalid(FixedControlProblem::Aliased));
            }
            Self {
                identity: FileIdentity::from_fixed_words(
                    u64::from(info.dwVolumeSerialNumber),
                    (u64::from(info.nFileIndexHigh) << 32) | u64::from(info.nFileIndexLow),
                ),
                kind: if info.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY != 0 {
                    FixedControlKind::Directory
                } else {
                    FixedControlKind::File
                },
                len: (u64::from(info.nFileSizeHigh) << 32) | u64::from(info.nFileSizeLow),
                links: u64::from(info.nNumberOfLinks),
                modified: [basic.LastWriteTime, 0],
                changed: [basic.ChangeTime, 0],
            }
        };
        #[cfg(not(any(unix, windows)))]
        return Err(FixedControlError::Invalid(FixedControlProblem::WrongKind));
        #[cfg(any(unix, windows))]
        {
            if stamp.kind != kind {
                return Err(FixedControlError::Invalid(FixedControlProblem::WrongKind));
            }
            if kind == FixedControlKind::File && stamp.links != 1 {
                return Err(FixedControlError::Invalid(FixedControlProblem::Aliased));
            }
            Ok(stamp)
        }
    }
    #[track_caller]
    pub(crate) fn recheck(&self, file: &File) -> Result<(), FixedControlError> {
        let actual = Self::capture(file, self.kind)?;
        if actual != *self {
            #[cfg(test)]
            if std::env::var_os("CGRAPH_CLEANUP_TRACE").is_some() {
                eprintln!(
                    "cleanup stamp changed at {}: expected {self:?}, actual {actual:?}",
                    std::panic::Location::caller()
                );
            }
            return Err(FixedControlError::Invalid(FixedControlProblem::Changed));
        }
        Ok(())
    }
}

impl FixedFileStamp {
    pub(crate) fn binding_digest(&self) -> [u8; 32] {
        use sha2::{Digest, Sha256};
        let mut hash = Sha256::new();
        let (a, b) = self.identity.fixed_words();
        hash.update(a.to_le_bytes());
        hash.update(b.to_le_bytes());
        hash.update(self.len.to_le_bytes());
        hash.update(self.links.to_le_bytes());
        hash.update([match self.kind {
            FixedControlKind::File => 0,
            FixedControlKind::Directory => 1,
        }]);
        for part in self.modified.into_iter().chain(self.changed) {
            hash.update(part.to_le_bytes());
        }
        hash.finalize().into()
    }
}

impl FixedFileStamp {
    pub(crate) fn encode_checkpoint(&self, out: &mut [u8; 80]) {
        out.fill(0);
        out[..8].copy_from_slice(&1u64.to_le_bytes());
        let (a, b) = self.identity.fixed_words();
        out[8..16].copy_from_slice(&a.to_le_bytes());
        out[16..24].copy_from_slice(&b.to_le_bytes());
        out[24] = match self.kind {
            FixedControlKind::File => 0,
            FixedControlKind::Directory => 1,
        };
        out[32..40].copy_from_slice(&self.len.to_le_bytes());
        out[40..48].copy_from_slice(&self.links.to_le_bytes());
        for (index, value) in self.modified.into_iter().chain(self.changed).enumerate() {
            out[48 + index * 8..56 + index * 8].copy_from_slice(&value.to_le_bytes());
        }
    }
    pub(crate) fn decode_checkpoint(input: &[u8; 80]) -> Result<Self, FixedControlError> {
        if u64::from_le_bytes(input[..8].try_into().unwrap()) != 1
            || input[25..32].iter().any(|b| *b != 0)
        {
            return Err(FixedControlProblem::InvalidRecord.into());
        }
        let kind = match input[24] {
            0 => FixedControlKind::File,
            1 => FixedControlKind::Directory,
            _ => return Err(FixedControlProblem::InvalidRecord.into()),
        };
        let links = u64::from_le_bytes(input[40..48].try_into().unwrap());
        if kind == FixedControlKind::File && links != 1 {
            return Err(FixedControlProblem::Aliased.into());
        }
        let time = |offset| i64::from_le_bytes(input[offset..offset + 8].try_into().unwrap());
        Ok(Self {
            identity: FileIdentity::from_fixed_words(
                u64::from_le_bytes(input[8..16].try_into().unwrap()),
                u64::from_le_bytes(input[16..24].try_into().unwrap()),
            ),
            kind,
            len: u64::from_le_bytes(input[32..40].try_into().unwrap()),
            links,
            modified: [time(48), time(56)],
            changed: [time(64), time(72)],
        })
    }
}

/// Path-free fixed authority; cannot cross threads or survive as Send facts.
/// The handle is closed on every failed acquisition, error and unwind.
pub(crate) struct FixedLockedFile {
    file: File,
    mode: LockMode,
    _same_thread: std::marker::PhantomData<std::rc::Rc<()>>,
}
impl FixedLockedFile {
    pub(crate) fn try_lock(file: File, mode: LockMode) -> Result<Option<Self>, FixedControlError> {
        let result = match mode {
            LockMode::Shared => FileExt::try_lock_shared(&file),
            LockMode::Exclusive => FileExt::try_lock_exclusive(&file),
        };
        match result {
            Ok(()) => Ok(Some(Self {
                file,
                mode,
                _same_thread: std::marker::PhantomData,
            })),
            Err(error) if is_lock_contended(&error) => {
                #[cfg(test)]
                if std::env::var_os("CGRAPH_CLEANUP_TRACE").is_some() {
                    eprintln!(
                        "cleanup control lock contended: identity={:?} mode={}",
                        file_identity(&file),
                        if mode == LockMode::Exclusive {
                            "exclusive"
                        } else {
                            "shared"
                        }
                    );
                }
                Ok(None)
            }
            Err(error) => Err(error.into()),
        }
    }
    pub(crate) fn file(&self) -> &File {
        &self.file
    }
    pub(crate) fn mode(&self) -> LockMode {
        self.mode
    }
}
impl Drop for FixedLockedFile {
    fn drop(&mut self) {
        let _ = FileExt::unlock(&self.file);
    }
}

impl FixedLockedFile {
    pub(crate) fn matches_fixed_current(
        &self,
        current: &FixedFileStamp,
        mode: LockMode,
    ) -> Result<bool, FixedControlError> {
        Ok(self.mode == mode
            && FixedFileStamp::capture(&self.file, FixedControlKind::File)?.identity()
                == current.identity())
    }
    pub(crate) fn matches_fixed_header(
        &self,
        expected: &[u8; COORDINATION_HEADER_BYTES],
    ) -> Result<bool, FixedControlError> {
        let stamp = FixedFileStamp::capture(&self.file, FixedControlKind::File)?;
        let mut bytes = [0; COORDINATION_HEADER_BYTES];
        if !read_coordination_header(&self.file, &mut bytes)? {
            return Ok(false);
        }
        stamp.recheck(&self.file)?;
        Ok(bytes == *expected)
    }
}

impl From<std::io::ErrorKind> for FixedControlError {
    fn from(kind: std::io::ErrorKind) -> Self {
        Self::Io(kind.into())
    }
}

impl From<FixedControlProblem> for FixedControlError {
    fn from(problem: FixedControlProblem) -> Self {
        Self::Invalid(problem)
    }
}
