use super::{invalid, FixedControlError, LegacyClosedVersion, LegacyStreamHeader};

pub(super) fn verify(
    bytes: &[u8],
    version: LegacyClosedVersion,
    original: &LegacyStreamHeader,
) -> Result<(), FixedControlError> {
    let stored = LegacyClosedVersion::decode_checkpoint(bytes[2056..2568].try_into().unwrap())?;
    if !version.same_job_source(&stored)
        || !version.same_job_source(&original.source_version().ok_or_else(invalid)?)
    {
        return Err(invalid());
    }
    Ok(())
}
