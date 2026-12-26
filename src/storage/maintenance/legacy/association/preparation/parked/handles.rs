use crate::storage::maintenance::legacy::association::{
    File, LegacyAssociationPreparation, Path, ReferenceEpoch, RootedDirectory,
};

/// Pure bounded preparation. The caller supplies actual resolved source handles
/// and a certified replay reader; this function creates no reference authority.
#[allow(clippy::too_many_arguments)]
impl LegacyAssociationPreparation {
    pub(in crate::storage) fn source_matches(
        &self,
        database: &File,
        manifest: &File,
        root: &RootedDirectory,
        path: &Path,
        repository: &Path,
        expected: &ReferenceEpoch,
    ) -> bool {
        self.database_stamp.recheck(database).is_ok()
            && self.manifest_stamp.recheck(manifest).is_ok()
            && self.artifact_root.identity() == root.identity()
            && self.artifact_root_path == path
            && self.repository == repository
            && (self.closed_source_authorized || self.expected == *expected)
    }
    pub(in crate::storage) fn into_source_handles(self) -> (File, File) {
        (self.database, self.manifest)
    }
}
