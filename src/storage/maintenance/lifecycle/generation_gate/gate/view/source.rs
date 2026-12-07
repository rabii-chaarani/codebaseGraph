use std::fs::File;

use crate::error::NativeError;
use crate::storage::locks::{file_identity, FileIdentity, RootedDirectory};
use {
    crate::storage::maintenance::lifecycle::controls::SELECTOR_BYTES,
    crate::storage::maintenance::lifecycle::controls::SLOT_BYTES,
};

use crate::storage::maintenance::lifecycle::generation_gate::files::exact::exact;
use {
    crate::storage::maintenance::lifecycle::generation_gate::gate::names::images::START_DATA,
    crate::storage::maintenance::lifecycle::generation_gate::gate::names::images::START_SELECTOR,
};

pub(super) fn selector(
    root: &RootedDirectory,
    expected: FileIdentity,
) -> Result<(File, [u8; SELECTOR_BYTES]), NativeError> {
    let selector = root.open_readonly_file(START_SELECTOR)?;
    if file_identity(&selector)? != expected {
        return Err(NativeError::InvalidInput(
            "generation_gate_selector_changed".into(),
        ));
    }
    let image = exact(&selector)?;
    Ok((selector, image))
}

pub(super) fn slot(
    root: &RootedDirectory,
    expected: FileIdentity,
    index: usize,
) -> Result<[u8; SLOT_BYTES], NativeError> {
    let file = root.open_readonly_file(START_DATA[index])?;
    if file_identity(&file)? != expected {
        return Err(NativeError::InvalidInput(
            "generation_gate_slot_changed".into(),
        ));
    }
    exact(&file)
}
