use std::io::ErrorKind;

use crate::{
    error::NativeError,
    storage::{
        locks::{FileIdentity, RootedDirectory},
        maintenance::lifecycle::{
            generation_gate::{
                error::invalid,
                receipts::legacy::{read_legacy_final, LEGACY_FINAL_NAME},
            },
            generations::publication::successor::Successor,
        },
    },
};

mod create;

pub(super) fn close(
    old: &RootedDirectory,
    managed: FileIdentity,
    (id, len): ([u8; 128], u8),
    successor: &Successor,
) -> Result<(), NativeError> {
    match old.open_readonly_file(LEGACY_FINAL_NAME) {
        Ok(_) => {
            let (closed, _, _) = read_legacy_final(old, managed)?;
            if closed.scope != successor.owner.scope()
                || closed.generation != id
                || closed.generation_len != len
            {
                return Err(invalid("legacy_generation_final_scope_changed"));
            }
            Ok(())
        }
        Err(error) if error.kind() == ErrorKind::NotFound => {
            create::write(old, managed, (id, len), successor)
        }
        Err(error) => Err(error.into()),
    }
}
