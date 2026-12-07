use std::io::Write;

use crate::error::NativeError;
use crate::storage::locks::{FileIdentity, RootedDirectory};
use crate::storage::maintenance::lifecycle::generation_gate::receipts::origin::name::ORIGIN_NAME;
use crate::storage::maintenance::lifecycle::generations::publication::scope::Publisher;
use crate::storage::maintenance::lifecycle::generations::publication::successor::Successor;

mod payloads;
mod record;

pub(super) fn write(
    directory: &RootedDirectory,
    managed: FileIdentity,
    generation: ([u8; 128], u8),
    publisher: Publisher<'_>,
) -> Result<Successor, NativeError> {
    let record_file = directory.create_new(ORIGIN_NAME)?;
    let mut origin = record::prepare(directory, managed, generation, publisher, &record_file)?;
    payloads::sample(directory, &mut origin.leaves)?;
    let bytes = origin.checked_image()?;
    let mut cursor = &record_file;
    cursor.write_all(&bytes)?;
    record_file.sync_all()?;
    directory.sync_namespace()?;
    Ok(Successor::from_origin(
        origin.final_source(),
        origin.owner(),
        &bytes,
    ))
}
