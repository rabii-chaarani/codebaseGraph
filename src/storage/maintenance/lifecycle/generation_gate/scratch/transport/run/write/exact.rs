use std::fs::File;

use crate::error::NativeError;
use crate::storage::locks::{file_identity, FileIdentity, RootedDirectory};

use {
    crate::storage::maintenance::lifecycle::generation_gate::gate::names::images::START_DATA,
    crate::storage::maintenance::lifecycle::generation_gate::gate::names::images::START_SELECTOR,
};

pub(super) fn control(
    root: &RootedDirectory,
    controls: [FileIdentity; 3],
    index: u8,
) -> Result<File, NativeError> {
    let (name, id) = match index {
        0 => (START_SELECTOR, controls[0]),
        1 => (START_DATA[0], controls[1]),
        2 => (START_DATA[1], controls[2]),
        _ => {
            return Err(NativeError::InvalidInput(
                "generation_gate_transport_unknown".into(),
            ))
        }
    };
    let file = root.open_existing(name)?;
    if file_identity(&file)? != id {
        return Err(NativeError::InvalidInput(
            "generation_gate_control_replaced".into(),
        ));
    }
    Ok(file)
}
