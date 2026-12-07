use crate::storage::locks::FixedControlError;
use crate::storage::locks::RootedDirectory;
use crate::storage::maintenance::collection::candidate::absent;
use crate::storage::maintenance::collection::candidate::advance::leaf::error::invalid;

pub(super) fn require(directory: &RootedDirectory, name: &[u8]) -> Result<(), FixedControlError> {
    match directory.open_readonly_file(name) {
        Err(error) if absent(&error) => Ok(()),
        Err(error) => Err(error.into()),
        Ok(_) => Err(invalid()),
    }
}
