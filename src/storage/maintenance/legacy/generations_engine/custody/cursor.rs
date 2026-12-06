use super::super::{invalid, Job, LegacyNativeScope};
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::cursor::{CursorAddress, MaintenanceCursor, WorkCategory};
use crate::storage::maintenance::legacy::stream::protocol::LegacyStreamHeader;
use crate::storage::maintenance::legacy::stream::protocol::CURSOR_BYTES;

pub(in super::super) fn completed_cursor(
    job: &Job,
    original: &LegacyStreamHeader,
    installation: [u8; 32],
) -> Result<[u8; CURSOR_BYTES], FixedControlError> {
    let mut cursor =
        MaintenanceCursor::decode(original.cursor(), installation).map_err(|_| invalid())?;
    let (category, address) = match job.mode {
        LegacyNativeScope::ManagedGeneration => {
            (WorkCategory::LegacyNative, CursorAddress(job.member_name))
        }
        LegacyNativeScope::DefaultDirect => (WorkCategory::DefaultDirect, direct_address(job)?),
    };
    cursor.inspected(category, address);
    Ok(cursor.encode())
}

fn direct_address(job: &Job) -> Result<CursorAddress, FixedControlError> {
    let name = job
        .scope
        .database_path()
        .file_name()
        .ok_or_else(invalid)?
        .as_encoded_bytes();
    let mut address = [0; 128];
    if name.len() > address.len() {
        return Err(invalid());
    }
    address[..name.len()].copy_from_slice(name);
    Ok(CursorAddress(address))
}
