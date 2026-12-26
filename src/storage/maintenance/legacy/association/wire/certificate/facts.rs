use crate::storage::maintenance::legacy::association::{FixedFileStamp, LegacyCacheCertificate};

impl LegacyCacheCertificate {
    pub(crate) fn key(&self) -> [u8; 32] {
        self.key
    }
    pub(crate) fn stamp(&self) -> FixedFileStamp {
        self.stamp
    }
    pub(crate) fn payload_digest(&self) -> [u8; 32] {
        self.digest
    }
    pub(crate) fn loader_usable(&self) -> bool {
        self.loader_usable
    }
}
