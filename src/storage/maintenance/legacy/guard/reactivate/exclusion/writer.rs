mod lease;

use super::super::SourceAddress;
use crate::storage::layout::direct::controls::writer_lock_path;
use std::fs::File;
use {
    crate::storage::locks::open_fixed_control, crate::storage::locks::FixedControlError,
    crate::storage::locks::FixedControlKind, crate::storage::locks::FixedControlScratch,
    crate::storage::locks::WriterLease,
};

pub(in crate::storage::maintenance::legacy::guard::reactivate) fn require_writer(
    address: &SourceAddress<'_>,
    writer: &WriterLease,
    scratch: &mut FixedControlScratch,
) -> Result<File, FixedControlError> {
    let path = writer_lock_path(address.database, address.manifest);
    let file = open_fixed_control(&path, FixedControlKind::File, false, scratch)?;
    lease::verify(writer, &file)?;
    Ok(file)
}
