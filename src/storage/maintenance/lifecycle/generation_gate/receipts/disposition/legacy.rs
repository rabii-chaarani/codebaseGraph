use std::io::ErrorKind;

use crate::{
    error::NativeError,
    storage::{locks::RootedDirectory, maintenance::collection::budget::CleanupMemory},
};

use crate::storage::maintenance::lifecycle::generation_gate::{
    gate::parent::current_parent_scope,
    receipts::{disposition::GenerationDisposition, legacy::read_legacy_final},
};

pub(super) fn observe(
    root: &RootedDirectory,
    directory: &RootedDirectory,
    id: &[u8; 128],
    len: u8,
    memory: &CleanupMemory,
) -> GenerationDisposition {
    match read_legacy_final(directory, root.identity()) {
        Ok((closed, _, _))
            if &closed.generation == id
                && closed.generation_len == len
                && current_parent_scope(root, memory).is_ok_and(|scope| scope == closed.scope) =>
        {
            GenerationDisposition::Final
        }
        Err(NativeError::Io(error)) if error.kind() == ErrorKind::NotFound => {
            GenerationDisposition::Untracked
        }
        _ => GenerationDisposition::Unknown,
    }
}
