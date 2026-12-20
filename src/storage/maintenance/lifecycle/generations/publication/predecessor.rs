use std::io::ErrorKind;

use crate::{
    error::NativeError,
    storage::{
        locks::RootedDirectory,
        maintenance::lifecycle::generation_gate::{
            error::invalid, files::generation::open_generation, names::component::fixed_id,
            receipts::origin::read::read_origin,
        },
    },
};

use super::successor::Successor;

mod genuine;
mod legacy;

pub(super) fn close(
    root: &RootedDirectory,
    previous: &str,
    successor: &Successor,
) -> Result<(), NativeError> {
    let (id, len) = fixed_id(previous)?;
    if id == successor.receipt.generation {
        return Err(invalid("generation_self_retirement"));
    }
    let old = open_generation(root, &id, len)?;
    match read_origin(&old, root.identity()) {
        Ok((prior, bytes, _)) => genuine::close(
            &old,
            (id, len),
            prior.final_source(),
            prior.owner() == successor.owner,
            &bytes,
            successor,
        ),
        Err(NativeError::Io(error)) if error.kind() == ErrorKind::NotFound => {
            legacy::close(&old, root.identity(), (id, len), successor)
        }
        Err(error) => Err(error),
    }
}
