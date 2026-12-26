use super::{Path, SourceAddress};

impl<'a> SourceAddress<'a> {
    pub(in crate::storage::maintenance::legacy::guard::reactivate) fn new(
        database: &'a Path,
        manifest: &'a Path,
    ) -> Option<Self> {
        let parent = database
            .parent()
            .filter(|p| p.file_name().is_some_and(|name| name == ".codebaseGraph"))?;
        (manifest == parent.join("manifest.json")).then_some(Self {
            database,
            manifest,
            parent,
        })
    }
}
