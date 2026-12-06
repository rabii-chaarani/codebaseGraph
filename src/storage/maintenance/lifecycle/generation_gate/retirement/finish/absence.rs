use std::io::ErrorKind;

use crate::error::NativeError;
use crate::storage::locks::{FileIdentity, RootedDirectory};
use crate::storage::maintenance::lifecycle::generation_gate::names::directory::gen_name;

pub(super) fn verify(
    root: &RootedDirectory,
    namespace: FileIdentity,
    generation: &[u8; 128],
    generation_len: u8,
) -> Result<(), NativeError> {
    let generations = root.open_directory(b"generations")?;
    if generations.identity() != namespace {
        return Err(NativeError::InvalidInput(
            "generation_namespace_changed".into(),
        ));
    }
    let (name, n) = gen_name(generation, generation_len)?;
    match generations.open_directory_readonly(&name[..n]) {
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
        _ => Err(NativeError::InvalidInput(
            "generation_removal_name_reappeared".into(),
        )),
    }
}
