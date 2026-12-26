use crate::storage::maintenance::legacy::association::{
    FileIdentity, FixedFileStamp, LegacyAssociation, ReferenceEpoch,
};

mod backup;
mod source;

impl LegacyAssociation {
    pub(crate) fn source_epoch(&self) -> &ReferenceEpoch {
        &self.expected
    }
    pub(crate) fn artifact_root_identity(&self) -> FileIdentity {
        self.artifact_root
    }
    pub(crate) fn database_stamp(&self) -> FixedFileStamp {
        self.database
    }
    pub(crate) fn manifest_stamp(&self) -> FixedFileStamp {
        self.manifest
    }
    #[cfg(test)]
    pub(crate) fn cache_count(&self) -> u64 {
        self.cache_count
    }
    #[cfg(test)]
    pub(crate) fn cache_loader_usable(&self) -> bool {
        self.cache_loader_usable
    }
    pub(crate) fn cache_certificate(&self) -> [u8; 32] {
        self.cache_certificate
    }
}
