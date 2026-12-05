use super::{header::matches_held_header, File, FixedLockedFile, LockMode};
use crate::storage::locks::{
    FixedControlError, FixedControlKind, FixedFileStamp, COORDINATION_HEADER_BYTES,
};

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
        matches_held_header(&self.file, expected)
    }
    pub(crate) fn file(&self) -> &File {
        &self.file
    }
    pub(crate) fn mode(&self) -> LockMode {
        self.mode
    }
}
