use crate::storage::locks::{
    open_fixed_control, FixedControlError, FixedControlKind as Kind, FixedControlScratch,
    FixedLockedFile,
};
use crate::storage::maintenance::legacy::bootstrap::publication_recovery::gate::lock;
use std::io::ErrorKind;
use std::path::Path;

pub(super) fn open(
    path: &Path,
    removed: bool,
    scratch: &mut FixedControlScratch,
) -> Result<Option<FixedLockedFile>, FixedControlError> {
    match open_fixed_control(path, Kind::File, true, scratch) {
        Ok(file) => lock(file).map(Some),
        Err(FixedControlError::Io(error)) if error.kind() == ErrorKind::NotFound && removed => {
            Ok(None)
        }
        Err(error) => Err(error),
    }
}
