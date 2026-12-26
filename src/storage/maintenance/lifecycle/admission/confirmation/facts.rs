mod version;

pub(super) use version::legacy_confirmation_version;
pub(in crate::storage) use version::legacy_confirmation_version_from_records;
pub(crate) use version::LegacyConfirmationVersion;

use crate::storage::locks::{FileIdentity, FixedFileStamp};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct LegacyConfirmationSource {
    pub(crate) database: Option<FixedFileStamp>,
    pub(crate) manifest: Option<FixedFileStamp>,
    pub(crate) caches: [Option<FileIdentity>; 2],
    pub(crate) version: Option<LegacyConfirmationVersion>,
    pub(super) pair_binding: [u8; 32],
}
