use super::StagingAssociation;
use crate::storage::locks::FileIdentity;

impl StagingAssociation {
    pub(crate) fn root_identity(&self) -> FileIdentity {
        self.root
    }
    pub(crate) fn repository_identity(&self) -> FileIdentity {
        self.repository
    }
    pub(crate) fn source_context(&self) -> [u8; 32] {
        self.source_context
    }
    pub(crate) fn payload_count(&self) -> u64 {
        self.summary.payloads
    }
    pub(crate) fn row_count(&self) -> u64 {
        self.summary.rows
    }
    pub(crate) fn certificate_set_digest(&self) -> [u8; 32] {
        self.summary.digest
    }
}
