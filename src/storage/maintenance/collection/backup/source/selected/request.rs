use crate::storage::maintenance::collection::backup::{BackupAddress, LegacyAssociation};
use std::fs::File;

/// The selected historical cache, association and source pair move together
/// into the resulting backup plan to keep their identities pinned.
pub(crate) struct BackupSource {
    pub(crate) address: BackupAddress,
    pub(crate) association: LegacyAssociation,
    pub(crate) database: File,
    pub(crate) manifest: File,
}
