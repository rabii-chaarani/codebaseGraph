use super::{LockMode, LockedFile};
#[cfg(test)]
use crate::storage::locks::{fixed::locked::matches_held_header, COORDINATION_HEADER_BYTES};
use crate::storage::locks::{FixedControlError, FixedControlKind, FixedFileStamp};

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
        matches_held_header(file, expected)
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
