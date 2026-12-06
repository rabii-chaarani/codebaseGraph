use crate::storage::maintenance::collection::backup::BackupAddress;
use crate::storage::maintenance::legacy::bootstrap::LegacySourceOwner;
use std::path::Path;
use {
    crate::storage::maintenance::lifecycle::ownership::ReferenceDomain,
    crate::storage::maintenance::lifecycle::ownership::ReferenceEpoch,
};

pub(crate) struct AssociationScope<'a> {
    pub(crate) domain: &'a ReferenceDomain,
    pub(crate) expected: &'a ReferenceEpoch,
    pub(crate) artifact_root_path: &'a Path,
    pub(crate) repository_root: &'a Path,
    pub(crate) owner: Option<&'a LegacySourceOwner>,
    pub(crate) backup: Option<BackupAddress>,
}
