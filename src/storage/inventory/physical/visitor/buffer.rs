//! Keep the displayed path for the current entry without allocating a path
//! per descendant. A child appends its basename, and the caller restores the
//! parent length before resuming enumeration.
//!
//! Names come from the rooted directory visitor. Appending an OS separator
//! preserves the original encoding and the spelling of the observation root.

use std::path::Path;

use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::ReservedBytes,
};

use super::Problem;

const PATH_BYTES: usize = 65536;

pub(super) struct PathBuffer {
    bytes: ReservedBytes,
    pub(super) len: usize,
}

impl PathBuffer {
    pub(super) fn new(path: &Path, memory: &CleanupMemory) -> Result<Self, Problem> {
        let mut bytes = memory.reserve(PATH_BYTES)?.bytes(PATH_BYTES)?;
        // Keep the spelling supplied by the caller while charging a fixed
        // buffer. This is used to observe an unopenable entry without walking it.
        let root = path.as_os_str().as_encoded_bytes();
        if root.len() > PATH_BYTES {
            // Reject before copying, even when only the root would overflow.
            return Err(Problem::Limit);
        }
        bytes.as_mut_slice()[..root.len()].copy_from_slice(root);
        Ok(Self {
            bytes,
            len: root.len(),
        })
    }

    pub(super) fn path(&self) -> &Path {
        // SAFETY: roots and names originate in OsStr::as_encoded_bytes on
        // this platform. Separators preserve their encoding boundaries, and
        // the stored length always ends after an entire encoded component.
        Path::new(unsafe {
            std::ffi::OsStr::from_encoded_bytes_unchecked(&self.bytes.as_slice()[..self.len])
        })
    }

    pub(super) fn push(&mut self, name: &[u8]) -> Result<usize, Problem> {
        // Include a separator only when the parent does not already end in
        // one, which matters for Unix roots and Windows drive or UNC roots.
        let before = self.len;
        let separator = usize::from(
            !self.bytes.as_slice()[..before]
                .last()
                .is_some_and(|byte| std::path::is_separator(char::from(*byte))),
        );
        let length = name.len().checked_add(separator).ok_or(Problem::Limit)?;
        let free = &mut self.bytes.as_mut_slice()[before..];
        // A failed extension leaves the buffer naming the parent.
        let extension = free.get_mut(..length).ok_or(Problem::Limit)?;
        let (delimiter, name_bytes) = extension.split_at_mut(separator);
        delimiter.fill(std::path::MAIN_SEPARATOR as u8);
        name_bytes.copy_from_slice(name);
        // Recursion uses the new length only after the complete name is present.
        self.len = before + length;
        Ok(before)
    }
}
