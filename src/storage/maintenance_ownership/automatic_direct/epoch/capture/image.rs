use crate::storage::{
    locks::{read_fixed_range, FixedControlError, FixedFileStamp},
    maintenance_ownership::{
        automatic_direct::errors::{changed, native},
        encode_reference_epoch, ReferenceEpochRecord, REFERENCE_EPOCH_SIZE,
    },
};
use std::fs::File;

pub(super) fn verify(
    file: &File,
    stamp: &FixedFileStamp,
    epoch: &ReferenceEpochRecord,
) -> Result<[u8; REFERENCE_EPOCH_SIZE], FixedControlError> {
    let mut bytes = [0; REFERENCE_EPOCH_SIZE];
    read_fixed_range(file, 0, &mut bytes)?;
    stamp.recheck(file)?;
    if bytes != encode_reference_epoch(epoch).map_err(native)? {
        return Err(changed());
    }
    Ok(bytes)
}
