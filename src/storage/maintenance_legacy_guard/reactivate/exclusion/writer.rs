mod lease;

use super::super::super::super::layout::direct::controls::writer_lock_path;
use super::super::super::super::locks::{
    open_fixed_control, FixedControlError, FixedControlKind, FixedControlScratch, WriterLease,
};
use super::super::SourceAddress;
use std::fs::File;

pub(in crate::storage::maintenance_legacy_guard::reactivate) fn require_writer(
    address: &SourceAddress<'_>,
    writer: &WriterLease,
    scratch: &mut FixedControlScratch,
) -> Result<File, FixedControlError> {
    let path = writer_lock_path(address.database, address.manifest);
    let file = open_fixed_control(&path, FixedControlKind::File, false, scratch)?;
    lease::verify(writer, &file)?;
    Ok(file)
}
