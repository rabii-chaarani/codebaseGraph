use crate::error::NativeError;
use std::io::ErrorKind;

use crate::storage::locks::{FileIdentity, RootedDirectory};
use crate::storage::maintenance::lifecycle::generation_gate::receipts::origin::count::PAYLOADS;
use crate::storage::maintenance::lifecycle::generations::names::NAMES;
use crate::storage::maintenance::lifecycle::generations::removal::prepare::failure::RootPreparationError;

pub(super) fn require_absent(
    directory: &RootedDirectory,
    id: FileIdentity,
) -> Result<(), RootPreparationError> {
    if directory.identity() != id {
        return Err(RootPreparationError::Changed);
    }
    // Every admitted payload must already be absent from the directory.
    for name in &NAMES[..PAYLOADS] {
        match directory.open_readonly_file(name) {
            Ok(_) => return Err(RootPreparationError::PayloadRemains),
            Err(error) if error.kind() == ErrorKind::NotFound => {}
            Err(error) => return Err(NativeError::from(error).into()),
        }
    }
    Ok(())
}
