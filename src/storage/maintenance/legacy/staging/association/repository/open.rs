use super::super::super::StagingIssue;
use super::Repository;
use crate::storage::locks::path_identity;
use std::path::Path;

impl<'a> Repository<'a> {
    pub(in crate::storage::maintenance::legacy::staging::association) fn open(
        path: &'a Path,
    ) -> Result<Self, StagingIssue> {
        if !path.is_absolute() || !crate::storage::inventory::real_path(path) {
            return Err(StagingIssue::Unknown);
        }
        let name = path.to_str().ok_or(StagingIssue::Unknown)?.as_bytes();
        let label = path
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or(StagingIssue::Unknown)?
            .as_bytes();
        let id = path_identity(path).map_err(|_| StagingIssue::Changed)?;
        Ok(Self { name, label, id })
    }
}
