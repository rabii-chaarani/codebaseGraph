use std::fs;
use std::path::PathBuf;
use std::sync::Arc;

use crate::storage::locks::{FileIdentity, LockedFile};
use crate::storage::maintenance::legacy::guard::LegacyNativeUseGuard;

mod acquire;
mod convert;
pub(super) mod paths;
mod verify;

/// Physical-parent family ownership covers all equivalent filename spellings,
/// including absent-to-created resources. Basename guards remain secondary;
/// filesystem case folding/normalization is never emulated as authority. Raw
/// Direct pair-derived writer/journal keys stay unchanged.
#[derive(Debug)]
pub(crate) struct DatabaseUseLease {
    pub(super) resource: PathBuf,
    pub(super) parent: PathBuf,
    pub(super) parent_identity: FileIdentity,
    pub(super) family: Arc<LockedFile>,
    pub(super) lock: Arc<LockedFile>,
    pub(super) parent_pin: fs::File,
    pub(super) legacy_source: Option<LegacyNativeUseGuard>,
}
