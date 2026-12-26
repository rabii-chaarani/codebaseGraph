use crate::storage::locks::{FileIdentity, FixedControlError, RootedDirectory};
use crate::storage::maintenance::legacy::generations_engine::invalid;
use crate::storage::maintenance::missing_as_none;

pub(in super::super::super) fn open_cache_under_guard(
    root: &RootedDirectory,
    key: &[u8; 64],
    expected_shard: Option<FileIdentity>,
    expected_directory: Option<FileIdentity>,
) -> Result<Option<(RootedDirectory, RootedDirectory)>, FixedControlError> {
    let Some(shard) = missing_as_none(root.open_directory(&key[..2]))? else {
        return Ok(None);
    };
    if Some(shard.identity()) != expected_shard {
        return Err(invalid());
    }
    let Some(directory) = missing_as_none(shard.open_directory(key))? else {
        return Ok(None);
    };
    if Some(directory.identity()) != expected_directory {
        return Err(invalid());
    }
    Ok(Some((shard, directory)))
}
