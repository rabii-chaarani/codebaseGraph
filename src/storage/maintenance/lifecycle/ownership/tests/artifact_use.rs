use crate::storage::inventory::real_path;
use crate::storage::locks::path_identity;
use std::fs;

use super::*;

impl ArtifactUseLease {
    pub(super) fn cohort_verified(&self) -> Result<bool, NativeError> {
        self.revalidate()?;
        let path = self.root.join(".use-cohort.json");
        let Some((file, identity)) = open_cohort(&path)? else {
            return Ok(false);
        };
        let record: ArtifactCohortRecord = match serde_json::from_reader(&file) {
            Ok(record) => record,
            Err(_) => return Ok(false),
        };
        Ok(path_identity(&path)? == identity
            && record.version == 2
            && record.root == self.identity
            && record.coordination == self.lock.identity()?
            && self.lock.coordination_incarnation()? == Some(record.coordination_incarnation))
    }
}

pub(super) fn open_cohort(
    path: &std::path::Path,
) -> Result<Option<(fs::File, FileIdentity)>, NativeError> {
    if !real_path(path) {
        return Ok(None);
    }
    reject_file_alias(path)?;
    let identity = path_identity(path)?;
    let file = fs::File::open(path)?;
    if crate::storage::locks::file_identity(&file)? != identity {
        return Ok(None);
    }
    Ok(Some((file, identity)))
}
