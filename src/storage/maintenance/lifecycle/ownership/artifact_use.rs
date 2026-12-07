use std::path::PathBuf;

use crate::storage::locks::{FileIdentity, LockedFile};
use crate::storage::maintenance::legacy::guard::LegacySourceUseGuard;

use super::ReferenceActivity;

mod acquire;
mod convert;
mod create;
mod readers;
mod witness;

#[derive(Debug)]
pub(crate) struct ArtifactUseLease {
    pub(super) root: PathBuf,
    pub(super) identity: FileIdentity,
    pub(super) lock: LockedFile,
    pub(super) reference_activity: Option<ReferenceActivity>,
    pub(super) legacy_source: Option<LegacySourceUseGuard>,
}
