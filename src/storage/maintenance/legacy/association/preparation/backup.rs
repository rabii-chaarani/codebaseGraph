use crate::storage::maintenance::legacy::association::{
    backup_name, LegacyAssociationPreparation, LegacyIssue, Stage,
};

mod directory;

impl LegacyAssociationPreparation {
    /// Select one exact historical replacement directory before any scan. The
    /// name is an address only; complete producer/schema/native joins still run.
    pub(crate) fn select_backup_cache(
        &mut self,
        key: [u8; 32],
        name: &[u8],
    ) -> Result<(), LegacyIssue> {
        if self.stage != Stage::Catalog || self.backup.is_some() || !backup_name(key, name) {
            return Err(LegacyIssue::Unknown);
        }
        self.backup = Some(directory::capture(&self.artifact_root, key, name)?);
        Ok(())
    }
}
