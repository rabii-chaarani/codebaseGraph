use std::io::ErrorKind;

use crate::error::NativeError;
use crate::storage::locks::{FileIdentity, RootedDirectory};
use crate::storage::maintenance::lifecycle::generation_gate::error::invalid;
use crate::storage::maintenance::lifecycle::generation_gate::receipts::origin::read::read_origin;
use crate::storage::maintenance::lifecycle::generations::publication::scope::Publisher;

use super::super::successor::Successor;

pub(super) fn observe(
    directory: &RootedDirectory,
    managed: FileIdentity,
    (id, len): ([u8; 128], u8),
    publisher: Publisher<'_>,
) -> Result<Option<Successor>, NativeError> {
    match read_origin(directory, managed) {
        Ok((origin, bytes, _)) => {
            if origin.generation != id
                || origin.generation_len != len
                || origin.scope != publisher.scope
                || origin.writer != publisher.writer_identity()?
            {
                return Err(invalid("generation_existing_origin_changed"));
            }
            Ok(Some(Successor::from_origin(
                origin.final_source(),
                origin.owner(),
                &bytes,
            )))
        }
        Err(NativeError::Io(error)) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}
