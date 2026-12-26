use crate::storage::maintenance::legacy::association::{File, LegacyAssociation, RootedDirectory};

impl LegacyAssociation {
    pub(crate) fn matches(
        &self,
        database: &File,
        manifest: &File,
        artifact_root: &RootedDirectory,
    ) -> bool {
        self.database.recheck(database).is_ok()
            && self.manifest.recheck(manifest).is_ok()
            && artifact_root.identity() == self.artifact_root
    }
}
