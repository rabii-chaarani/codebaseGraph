use crate::storage::locks::{FixedControlError, RootedDirectory};
use crate::storage::maintenance::legacy::generations_engine::{
    control::Control, invalid, key_name, Job,
};

fn open(
    job: &Job,
    control: &Control,
) -> Result<(RootedDirectory, RootedDirectory), FixedControlError> {
    let root = RootedDirectory::open_readonly_root(
        job.scope.artifact_root(),
        job.closed_version().cache_identity(),
    )?;
    let name = key_name(control.key);
    let shard = root.open_directory_readonly(&name[..2])?;
    let directory = shard.open_directory_readonly(&name)?;
    if control.parent.is_some_and(|id| id != shard.identity())
        || control
            .directory
            .is_some_and(|id| id != directory.identity())
    {
        return Err(invalid());
    }
    Ok((shard, directory))
}

pub(super) fn optional_pair(
    job: &Job,
    control: &Control,
) -> Result<Option<(RootedDirectory, RootedDirectory)>, FixedControlError> {
    match open(job, control) {
        Ok(pair) => Ok(Some(pair)),
        Err(FixedControlError::Io(error)) if error.kind() == std::io::ErrorKind::NotFound => {
            Ok(None)
        }
        Err(error) => Err(error),
    }
}
