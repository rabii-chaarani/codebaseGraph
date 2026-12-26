use std::io::ErrorKind;

use crate::{
    error::NativeError,
    storage::{
        locks::RootedDirectory,
        maintenance::lifecycle::generation_gate::gate::names::images::{
            START_DATA, START_SELECTOR,
        },
    },
};

pub(super) fn require_absent(root: &RootedDirectory) -> Result<(), NativeError> {
    for name in [START_DATA[0], START_DATA[1], START_SELECTOR] {
        match root.open_readonly_file(name) {
            Ok(_) => {
                return Err(NativeError::InvalidInput(
                    "generation_gate_incomplete".into(),
                ))
            }
            Err(error) if error.kind() == ErrorKind::NotFound => {}
            Err(error) => return Err(error.into()),
        }
    }
    Ok(())
}
