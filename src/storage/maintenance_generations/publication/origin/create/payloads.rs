use std::io::ErrorKind;

use crate::error::NativeError;
use crate::storage::locks::RootedDirectory;
use crate::storage::maintenance_generation_gate::files::{recheck::recheck, stamp::stamp};
use crate::storage::maintenance_generation_gate::receipts::origin::{
    count::PAYLOADS, leaf::BoundLeaf,
};
use crate::storage::maintenance_generations::names::NAMES;
use crate::storage::maintenance_origin::hash_payload;

pub(super) fn sample(
    directory: &RootedDirectory,
    leaves: &mut [Option<BoundLeaf>; PAYLOADS],
) -> Result<(), NativeError> {
    for (index, (name, leaf)) in NAMES[..PAYLOADS].iter().zip(leaves).enumerate() {
        let file = match directory.open_readonly_file(name) {
            Ok(file) => file,
            Err(error) if error.kind() == ErrorKind::NotFound && index >= 4 => continue,
            Err(error) => return Err(error.into()),
        };
        let before = stamp(&file)?;
        let (len, hash) = hash_payload(&file)?;
        recheck(before, &file)?;
        *leaf = Some(BoundLeaf {
            id: before.identity(),
            len,
            hash,
            stamp_digest: before.binding_digest(),
        });
    }
    Ok(())
}
