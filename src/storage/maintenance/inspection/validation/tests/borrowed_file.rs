use crate::storage::maintenance::inspection::validation::{
    ByteSource, CleanupMemory, MemoryReservation, ValidationIssue,
};

use std::{fs::File, io};

/// Borrows a dedicated, already-open preparation handle; no path is allocated
/// or opened and no file identity/association/immutability is certified.
///
/// The mutable borrow excludes concurrent ordinary cursor use through this
/// handle. The caller must also exclude cursor-sharing clones. On Windows,
/// seek_read moves the native cursor; Unix read_at does not. Never borrow a
/// producer's sequential-writing handle here. File/type/stamp authority remains
/// the caller's later noncreating S2 preparation, not this length observation.
pub(crate) struct BorrowedFileSource<'a> {
    file: &'a File,
    length: u64,
    _floor: MemoryReservation,
}
impl<'a> BorrowedFileSource<'a> {
    pub(crate) fn new(file: &'a mut File, memory: &CleanupMemory) -> Result<Self, ValidationIssue> {
        let floor = std::mem::size_of::<Self>()
            .checked_add(std::mem::size_of::<std::fs::Metadata>())
            .and_then(|n| n.checked_add(128))
            .ok_or(ValidationIssue::Overflow)?;
        let reservation = memory.reserve(floor)?;
        let metadata = file.metadata().map_err(|e| ValidationIssue::Io(e.kind()))?;
        if !metadata.is_file() {
            return Err(ValidationIssue::Schema);
        }
        Ok(Self {
            file,
            length: metadata.len(),
            _floor: reservation,
        })
    }
}
impl ByteSource for BorrowedFileSource<'_> {
    fn len(&self) -> u64 {
        self.length
    }
    fn read_at(&self, offset: u64, output: &mut [u8]) -> Result<usize, ValidationIssue> {
        let remaining = self
            .length
            .checked_sub(offset)
            .ok_or(ValidationIssue::InvalidSpan)?;
        let count = remaining.min(output.len() as u64) as usize;
        let output = &mut output[..count];
        loop {
            #[cfg(unix)]
            let result = std::os::unix::fs::FileExt::read_at(self.file, output, offset);
            #[cfg(windows)]
            let result = std::os::windows::fs::FileExt::seek_read(self.file, output, offset);
            #[cfg(not(any(unix, windows)))]
            return Err(ValidationIssue::UnsupportedPositionedRead);
            #[cfg(any(unix, windows))]
            match result {
                Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                Err(e) => return Err(ValidationIssue::Io(e.kind())),
                Ok(n) => return Ok(n),
            }
        }
    }
}
