mod image;

use {
    crate::storage::locks::FixedControlError, crate::storage::locks::FixedControlKind,
    crate::storage::locks::FixedFileStamp, crate::storage::locks::RootedDirectory,
    crate::storage::maintenance::lifecycle::ownership::automatic_direct::errors::changed,
    crate::storage::maintenance::lifecycle::ownership::ReferenceEpoch,
    crate::storage::maintenance::lifecycle::ownership::REFERENCE_EPOCH_FILE,
    crate::storage::maintenance::lifecycle::ownership::REFERENCE_EPOCH_SIZE,
};

pub(in crate::storage::maintenance::lifecycle::ownership::automatic_direct) struct EpochImage {
    pub(in crate::storage::maintenance::lifecycle::ownership::automatic_direct) stamp:
        FixedFileStamp,
    pub(in crate::storage::maintenance::lifecycle::ownership::automatic_direct) bytes:
        [u8; REFERENCE_EPOCH_SIZE],
}

pub(in crate::storage::maintenance::lifecycle::ownership::automatic_direct) fn capture(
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
