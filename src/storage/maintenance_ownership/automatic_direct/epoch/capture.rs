mod image;

use crate::storage::{
    locks::{FixedControlError, FixedControlKind, FixedFileStamp, RootedDirectory},
    maintenance_ownership::{
        automatic_direct::errors::changed, ReferenceEpoch, REFERENCE_EPOCH_FILE,
        REFERENCE_EPOCH_SIZE,
    },
};

pub(in crate::storage::maintenance_ownership::automatic_direct) struct EpochImage {
    pub(in crate::storage::maintenance_ownership::automatic_direct) stamp: FixedFileStamp,
    pub(in crate::storage::maintenance_ownership::automatic_direct) bytes:
        [u8; REFERENCE_EPOCH_SIZE],
}

pub(in crate::storage::maintenance_ownership::automatic_direct) fn capture(
    root: &RootedDirectory,
    epoch: &ReferenceEpoch,
) -> Result<EpochImage, FixedControlError> {
    let file = root.open_readonly_file(REFERENCE_EPOCH_FILE.as_bytes())?;
    let stamp = FixedFileStamp::capture(&file, FixedControlKind::File)?;
    if stamp.identity() != epoch.file || stamp.len() != REFERENCE_EPOCH_SIZE as u64 {
        return Err(changed());
    }
    let bytes = image::verify(&file, &stamp, &epoch.record)?;
    Ok(EpochImage { stamp, bytes })
}
