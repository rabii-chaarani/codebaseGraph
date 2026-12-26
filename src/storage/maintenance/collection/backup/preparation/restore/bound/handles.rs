use crate::storage::maintenance::collection::backup::{
    changed, fixed_issue, open_current_source, BackupAddress, File, FixedControlError,
    RestoreControl, RootedDirectory,
};

use super::Request;

pub(super) fn directories(
    request: &Request<'_>,
    control: &RestoreControl,
    address: &BackupAddress,
) -> Result<(RootedDirectory, RootedDirectory), FixedControlError> {
    let canonical = address.canonical();
    let root =
        RootedDirectory::open_readonly_root(request.domain.artifact_root(), control.record.root)?;
    let shard = root.open_directory_readonly(&canonical[..2])?;
    if shard.identity() != control.record.shard {
        return Err(changed());
    }
    Ok((root, shard))
}

pub(super) fn source_pair(
    request: &Request<'_>,
    control: &RestoreControl,
) -> Result<(File, File), FixedControlError> {
    let (database, manifest) =
        open_current_source(request.target, request.memory).map_err(fixed_issue)?;
    control.database.recheck(&database)?;
    control.manifest.recheck(&manifest)?;
    Ok((database, manifest))
}
