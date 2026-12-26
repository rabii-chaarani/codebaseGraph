use crate::storage::maintenance::collection::backup::{
    File, FixedControlError, FixedFileStamp, RootedDirectory,
};

use crate::storage::maintenance::lifecycle::origin::ORIGIN_NAME;
use std::io;

pub(super) fn open(
    source: &RootedDirectory,
    stamp: FixedFileStamp,
) -> Result<Option<File>, FixedControlError> {
    match source.open_readonly_file(ORIGIN_NAME) {
        Ok(receipt) => {
            stamp.recheck(&receipt)?;
            Ok(Some(receipt))
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error.into()),
    }
}
