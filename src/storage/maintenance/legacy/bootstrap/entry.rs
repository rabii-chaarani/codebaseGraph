pub(super) mod checked;
pub(super) mod locked;
use crate::storage::locks::{
    open_fixed_control, FixedControlError, FixedControlKind as Kind, FixedControlScratch,
    FixedFileStamp,
};
use std::io::ErrorKind;
use std::path::Path;

#[derive(Clone, Copy)]
pub(super) struct Entry {
    pub(super) stamp: Option<FixedFileStamp>,
    pub(super) kind: Kind,
}

pub(super) fn capture(
    path: &Path,
    kind: Kind,
    optional: bool,
    scratch: &mut FixedControlScratch,
) -> Result<Entry, FixedControlError> {
    let stamp = match open_fixed_control(path, kind, false, scratch) {
        Ok(file) => Some(FixedFileStamp::capture(&file, kind)?),
        Err(FixedControlError::Io(error)) if optional && error.kind() == ErrorKind::NotFound => {
            None
        }
        Err(error) => return Err(error),
    };
    Ok(Entry { stamp, kind })
}
