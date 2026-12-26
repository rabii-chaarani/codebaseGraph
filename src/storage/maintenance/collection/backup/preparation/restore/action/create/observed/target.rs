use crate::storage::maintenance::collection::backup::{FixedControlError, RootedDirectory};

use super::Bound;
use std::io;

pub(super) fn open(
    bound: &Bound,
    had_creator: bool,
) -> Result<Option<RootedDirectory>, FixedControlError> {
    let canonical = bound.address.canonical();
    match bound.shard.open_directory_readonly(&canonical) {
        Ok(directory) => Ok(Some(directory)),
        Err(error) if !had_creator && error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error.into()),
    }
}
