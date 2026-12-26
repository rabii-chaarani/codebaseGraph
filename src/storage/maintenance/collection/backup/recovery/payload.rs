use crate::storage::maintenance::collection::backup::{
    changed, File, FixedControlError, FixedControlKind, FixedFileStamp,
};

mod bytes;

pub(in crate::storage::maintenance::collection::backup) fn verify_digest(
    file: &File,
    len: u64,
    expected: [u8; 32],
    cancel: &dyn Fn() -> bool,
) -> Result<(), FixedControlError> {
    let before = FixedFileStamp::capture(file, FixedControlKind::File)?;
    if before.len() != len {
        return Err(changed());
    }
    let actual = bytes::digest(file, len, cancel)?;
    before.recheck(file)?;
    if actual != expected {
        return Err(changed());
    }
    Ok(())
}
