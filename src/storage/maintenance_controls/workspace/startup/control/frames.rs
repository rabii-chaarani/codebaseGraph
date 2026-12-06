use super::{NativeError, RootedDirectory, WorkspaceControl};
use crate::storage::maintenance_controls::{
    invalid_control_io, number, read_exact_image, PublisherBinding, SLOT_BYTES,
};

mod files;
mod selected;

pub(super) fn read(
    directory: &RootedDirectory,
    binding: &PublisherBinding,
    nonce: &[u8; 32],
) -> Result<WorkspaceControl, NativeError> {
    let files = files::open(directory, binding)?;
    let slots = [
        read_exact_image::<SLOT_BYTES>(&files.data0)?,
        read_exact_image::<SLOT_BYTES>(&files.data1)?,
    ];
    let active = selected::active(&files.selector, &slots, nonce).ok_or_else(invalid_control_io)?;
    let bytes = &slots[active];
    let len = number(&bytes[48..56]) as usize;
    Ok(WorkspaceControl::decode(&bytes[56..56 + len]).map_err(|_| invalid_control_io())?)
}
