use super::{FileIdentity, FixedFileStamp, LegacyClosedVersion, LegacyPhase};

impl LegacyClosedVersion {
    pub(crate) fn root_identity(&self) -> FileIdentity {
        self.root
    }
    pub(crate) fn member_identity(&self) -> FileIdentity {
        self.member
    }
    pub(crate) fn phase(&self) -> LegacyPhase {
        self.phase
    }
    pub(crate) fn cache_identity(&self) -> FileIdentity {
        self.cache
    }
    pub(crate) fn database_stamp(&self) -> Option<FixedFileStamp> {
        self.database
    }
    pub(crate) fn manifest_stamp(&self) -> Option<FixedFileStamp> {
        self.manifest
    }
}
