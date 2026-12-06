use super::super::super::{invalid_control_io, DATA_NAMES, SLOT_BYTES};
use super::{NativeError, RootPublicationLease};
use crate::storage::locks::file_identity;
use std::fs::File;

pub(super) fn open(
    lease: &RootPublicationLease<'_, '_>,
    index: usize,
) -> Result<File, NativeError> {
    let file = lease.directory.open_existing(DATA_NAMES[index])?;
    if file_identity(&file)? != lease.binding.data[index]
        || file.metadata()?.len() != SLOT_BYTES as u64
    {
        return Err(invalid_control_io().into());
    }
    Ok(file)
}
