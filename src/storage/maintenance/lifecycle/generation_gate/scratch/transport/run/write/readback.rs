use std::fs::File;
use std::io::{Read, Seek, SeekFrom};

use crate::{
    error::NativeError,
    storage::maintenance::{
        collection::budget::MutationGrant,
        lifecycle::generation_gate::{retirement::grant::grant_error, scratch::TransportStep},
    },
};

pub(super) fn verify(
    mut cursor: &File,
    step: &TransportStep,
    readback: &mut [u8],
    grant: &mut MutationGrant,
) -> Result<(), NativeError> {
    grant.check_time().map_err(grant_error)?;
    cursor.seek(SeekFrom::Start(step.offset))?;
    cursor.read_exact(&mut readback[..step.len])?;
    if readback[..step.len] != step.bytes[..step.len] {
        return Err(NativeError::InvalidInput(
            "generation_gate_write_changed".into(),
        ));
    }
    Ok(())
}
