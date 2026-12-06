use crate::storage::maintenance::lifecycle::admission::LegacyConfirmationSource;
use {
    crate::storage::locks::FixedControlError, crate::storage::locks::FixedControlProblem,
    crate::storage::locks::FixedFileStamp,
};

pub(super) fn stamp(
    bytes: &[u8],
    at: usize,
    present: bool,
) -> Result<Option<FixedFileStamp>, FixedControlError> {
    read(
        bytes[at..at + 80].try_into().unwrap(),
        present,
        FixedFileStamp::decode_checkpoint,
    )
}

pub(super) fn source(
    bytes: &[u8],
    present: bool,
) -> Result<Option<LegacyConfirmationSource>, FixedControlError> {
    read(
        bytes[512..1024].try_into().unwrap(),
        present,
        LegacyConfirmationSource::decode_checkpoint,
    )
}

fn read<T, const N: usize>(
    bytes: &[u8; N],
    present: bool,
    decode: impl FnOnce(&[u8; N]) -> Result<T, FixedControlError>,
) -> Result<Option<T>, FixedControlError> {
    if present {
        return decode(bytes).map(Some);
    }
    if bytes.iter().any(|byte| *byte != 0) {
        return Err(FixedControlError::Invalid(
            FixedControlProblem::InvalidRecord,
        ));
    }
    Ok(None)
}
