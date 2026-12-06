use crate::storage::maintenance::legacy::association::{
    FileIdentity, FixedFileStamp, LegacyAssociation,
};

impl LegacyAssociation {
    pub(crate) fn selected_backup_loader_usable(&self) -> Option<bool> {
        self.backup_loader_usable
    }
    pub(crate) fn selected_backup_matches(
        &self,
        key: [u8; 32],
        directory: FileIdentity,
        stamp: FixedFileStamp,
    ) -> bool {
        self.backup
            .is_some_and(|b| b.key == key && b.directory == directory && b.stamp == stamp)
    }
}
