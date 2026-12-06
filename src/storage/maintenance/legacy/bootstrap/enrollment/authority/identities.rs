use super::{FixedLockedFile, LegacyEnrollmentAuthority};
use crate::storage::locks::{
    FileIdentity, FixedControlError, FixedControlKind as Kind, FixedFileStamp,
};

impl LegacyEnrollmentAuthority<'_> {
    pub(crate) fn writer_identity(&self) -> Result<FileIdentity, FixedControlError> {
        Ok(FixedFileStamp::capture(self.writer.file(), Kind::File)?.identity())
    }
    pub(crate) fn artifact_use_identity(&self) -> Result<FileIdentity, FixedControlError> {
        Ok(FixedFileStamp::capture(self.root_use.file(), Kind::File)?.identity())
    }
    pub(crate) fn artifact_use_guard(&self) -> &FixedLockedFile {
        self.root_use
    }
    pub(crate) fn proposed_artifact_incarnation(&self) -> [u8; 32] {
        self.incarnation
    }
}
