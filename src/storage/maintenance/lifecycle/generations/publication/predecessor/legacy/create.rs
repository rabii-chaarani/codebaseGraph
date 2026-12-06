use std::io::Write;

use crate::error::NativeError;
use crate::storage::locks::{FileIdentity, RootedDirectory};
use crate::storage::maintenance::lifecycle::generation_gate::error::invalid;
use crate::storage::maintenance::lifecycle::generation_gate::receipts::legacy::LEGACY_FINAL_NAME;
use crate::storage::maintenance::lifecycle::generations::publication::successor::Successor;

mod record;
mod source;

pub(super) fn write(
    old: &RootedDirectory,
    managed: FileIdentity,
    identity: ([u8; 128], u8),
    successor: &Successor,
) -> Result<(), NativeError> {
    let sources = source::read(old)?;
    let file = old.create_new(LEGACY_FINAL_NAME)?;
    let mut operation = [0; 32];
    getrandom::fill(&mut operation).map_err(|_| invalid("legacy_final_entropy_unavailable"))?;
    let prior = record::Prior {
        identity,
        managed,
        directory: old,
        file: &file,
        payloads: sources,
        operation,
    };
    let record = record::prepare(prior, successor)?;
    let mut cursor = &file;
    cursor.write_all(&record.encode())?;
    file.sync_all()?;
    old.sync_namespace()?;
    Ok(())
}
