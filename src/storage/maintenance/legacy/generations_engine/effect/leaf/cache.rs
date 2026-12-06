use crate::storage::locks::{FileIdentity, FixedControlError, RootedDirectory};
use crate::storage::maintenance::legacy::generations_engine::invalid;

pub(in super::super::super) fn open_cache_under_guard(
    root: &RootedDirectory,
    key: &[u8; 64],
    expected_shard: Option<FileIdentity>,
    expected_directory: Option<FileIdentity>,
) -> Result<Option<(RootedDirectory, RootedDirectory)>, FixedControlError> {
    let shard = match root.open_directory(&key[..2]) {
        Ok(d) => d,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e.into()),
    };
    if Some(shard.identity()) != expected_shard {
        return Err(invalid());
    }
    let directory = match shard.open_directory(key) {
        Ok(d) => d,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e.into()),
    };
    if Some(directory.identity()) != expected_directory {
        return Err(invalid());
    }
    Ok(Some((shard, directory)))
}
