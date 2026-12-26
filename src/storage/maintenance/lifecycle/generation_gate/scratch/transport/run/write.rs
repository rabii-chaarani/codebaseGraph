use std::io::{Seek, SeekFrom, Write};

use crate::error::NativeError;
use crate::storage::locks::{FileIdentity, RootedDirectory};
use crate::storage::maintenance::collection::budget::MutationGrant;

use crate::storage::maintenance::lifecycle::generation_gate::scratch::TransportStep;

mod exact;
mod readback;

pub(super) fn step(
    root: &RootedDirectory,
    controls: [FileIdentity; 3],
    step: &TransportStep,
    readback: &mut [u8],
    grant: &mut MutationGrant,
) -> Result<(), NativeError> {
    let file = exact::control(root, controls, step.file)?;
    let mut cursor = &file;
    cursor.seek(SeekFrom::Start(step.offset))?;
    cursor.write_all(&step.bytes[..step.len])?;
    file.sync_all()?;
    readback::verify(&file, step, readback, grant)
}
