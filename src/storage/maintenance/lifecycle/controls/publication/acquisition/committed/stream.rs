use super::{NativeError, RootedDirectory};
use crate::storage::locks::{file_identity, FileIdentity};
use crate::storage::maintenance::lifecycle::controls::STREAM_NAME;

pub(super) fn same_name(
    directory: &RootedDirectory,
    expected: Option<FileIdentity>,
) -> Result<bool, NativeError> {
    let Some(expected) = expected else {
        return Ok(true);
    };
    let file = directory.open_readonly_file(STREAM_NAME)?;
    Ok(file_identity(&file)? == expected)
}
