use crate::storage::maintenance::collection::backup::{
    changed, File, FixedControlError, FixedFileStamp, MutationGrant, RootedDirectory,
};

use super::ORIGIN_NAME;
use std::io;

pub(super) fn remove(
    source: &RootedDirectory,
    file: Option<&File>,
    expected: FixedFileStamp,
    grant: &mut MutationGrant,
) -> Result<(), FixedControlError> {
    let Some(file) = file else {
        return match source.open_readonly_file(ORIGIN_NAME) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
            _ => Err(changed()),
        };
    };
    expected.recheck(file)?;
    expected.recheck(&source.open_readonly_file(ORIGIN_NAME)?)?;
    grant.check_time()?;
    source.unlink_file(ORIGIN_NAME, expected.identity())?;
    source.sync_namespace().map_err(Into::into)
}
