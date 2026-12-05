use std::io::ErrorKind;

use crate::error::NativeError;
use crate::storage::locks::RootedDirectory;
use crate::storage::maintenance_generation_gate::error::invalid;
use crate::storage::maintenance_generation_gate::receipts::final_record::source::FinalSource;
use crate::storage::maintenance_generation_gate::receipts::final_record::{
    name::FINAL_NAME, read::read_final,
};
use crate::storage::maintenance_generations::publication::successor::Successor;

mod create;

pub(super) fn close(
    old: &RootedDirectory,
    (id, len): ([u8; 128], u8),
    prior: FinalSource,
    same_owner: bool,
    bytes: &[u8],
    successor: &Successor,
) -> Result<(), NativeError> {
    if prior.generation != id || prior.generation_len != len || !same_owner {
        return Err(invalid("generation_predecessor_changed"));
    }
    match old.open_readonly_file(FINAL_NAME) {
        Ok(_) => read_final(old, prior, bytes).map(|_| ()),
        Err(error) if error.kind() == ErrorKind::NotFound => create::write(
            old,
            prior.managed,
            (id, len),
            prior.receipt,
            bytes,
            &successor.receipt,
        ),
        Err(error) => Err(error.into()),
    }
}
