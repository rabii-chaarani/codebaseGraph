use super::{
    has_format, invalid, validate_native_payload, FixedControlError, Job, LegacyClosedVersion,
    LegacyStreamHeader,
};

pub(in super::super::super) fn validated_header(
    bytes: &[u8],
    job: &Job,
    version: LegacyClosedVersion,
) -> Result<LegacyStreamHeader, FixedControlError> {
    if !has_format(bytes) {
        return Err(invalid());
    }
    let header = LegacyStreamHeader::decode(&bytes[8..2056])?;
    validate_native_payload(bytes, job, version, &header)?;
    Ok(header)
}
