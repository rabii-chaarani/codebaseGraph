use crate::storage::maintenance::collection::backup::{BackupAddress, RootedDirectory};

use super::{require_active, FairSelection};
use crate::storage::maintenance::{CursorAddress, WorkCategory};
use std::io;

pub(super) fn observe(
    shard: &RootedDirectory,
    prefix: &[u8],
    name: &[u8],
    selection: &mut FairSelection,
    cancel: &dyn Fn() -> bool,
) -> io::Result<()> {
    require_active(cancel)?;
    let Some(address) = BackupAddress::parse(name) else {
        return Ok(());
    };
    let canonical = address.canonical();
    if &canonical[..2] != prefix || address.name().len() > 128 {
        return Ok(());
    }
    match shard.open_directory_readonly(&canonical) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        _ => return Ok(()),
    }
    let mut bytes = [0; 128];
    bytes[..address.name().len()].copy_from_slice(address.name());
    selection.observe(WorkCategory::TemporaryOrBackup, CursorAddress(bytes));
    Ok(())
}
