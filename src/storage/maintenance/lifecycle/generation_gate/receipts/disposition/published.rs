use std::io::ErrorKind;

use crate::error::NativeError;
use crate::storage::locks::RootedDirectory;
use crate::storage::maintenance::collection::budget::CleanupMemory;
use crate::storage::maintenance::lifecycle::generation_gate::gate::parent::current_parent_scope;
use crate::storage::maintenance::lifecycle::generation_gate::receipts::final_record::read::read_final;
use crate::storage::maintenance::lifecycle::generation_gate::receipts::origin::read::read_origin;

use super::{legacy, GenerationDisposition};

pub(super) fn observe(
    root: &RootedDirectory,
    directory: &RootedDirectory,
    id: &[u8; 128],
    len: u8,
    memory: &CleanupMemory,
) -> GenerationDisposition {
    let (origin, bytes, _) = match read_origin(directory, root.identity()) {
        Ok(value) => value,
        Err(NativeError::Io(error)) if error.kind() == ErrorKind::NotFound => {
            return legacy::observe(root, directory, id, len, memory);
        }
        Err(_) => return GenerationDisposition::Unknown,
    };
    if &origin.generation != id
        || origin.generation_len != len
        || !current_parent_scope(root, memory).is_ok_and(|scope| scope == origin.scope)
    {
        return GenerationDisposition::Unknown;
    }
    match read_final(directory, origin.final_source(), &bytes) {
        Ok(_) => GenerationDisposition::Final,
        Err(NativeError::Io(error)) if error.kind() == ErrorKind::NotFound => {
            GenerationDisposition::Published
        }
        Err(_) => GenerationDisposition::Unknown,
    }
}
