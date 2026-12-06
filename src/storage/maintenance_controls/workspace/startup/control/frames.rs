use super::{NativeError, RootedDirectory, WorkspaceControl};
use crate::storage::maintenance_controls::{
    invalid_control_io, read_exact_image, records::committed_payload, PublisherBinding, SLOT_BYTES,
};

mod files;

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
    let payload =
        committed_payload(&files.selector, &slots, nonce).ok_or_else(invalid_control_io)?;
    Ok(WorkspaceControl::decode(payload).map_err(|_| invalid_control_io())?)
}
