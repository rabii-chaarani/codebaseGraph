use std::fs::File;
use {
    crate::storage::locks::read_fixed_range, crate::storage::locks::FixedControlError,
    crate::storage::locks::FixedFileStamp,
    crate::storage::maintenance::lifecycle::ownership::automatic_direct::errors::changed,
    crate::storage::maintenance::lifecycle::ownership::automatic_direct::errors::native,
    crate::storage::maintenance::lifecycle::ownership::encode_reference_epoch,
    crate::storage::maintenance::lifecycle::ownership::ReferenceEpochRecord,
    crate::storage::maintenance::lifecycle::ownership::REFERENCE_EPOCH_SIZE,
};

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
