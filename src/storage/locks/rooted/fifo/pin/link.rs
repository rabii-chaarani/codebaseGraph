mod native;

use super::{checked_fifo_name, CreatedContainmentFifo, RootedDirectory, WRITERS_FIFO};
use crate::storage::locks::{file_identity, rooted::anchor::native::native_io, FileIdentity};

pub(super) fn link_pin(
    root: &RootedDirectory,
    created: &CreatedContainmentFifo,
    registry: &RootedDirectory,
    pin_name: &[u8],
) -> std::io::Result<FileIdentity> {
    if pin_name == WRITERS_FIFO {
        return Err(std::io::ErrorKind::InvalidInput.into());
    }
    let pin = checked_fifo_name(pin_name)?;
    let source = checked_fifo_name(WRITERS_FIFO)?;
    let id = file_identity(created.file()).map_err(native_io)?;
    root.open_pinned_fifo(WRITERS_FIFO, id, 1)?;
    native::link(root, &source, registry, &pin)?;
    Ok(id)
}
