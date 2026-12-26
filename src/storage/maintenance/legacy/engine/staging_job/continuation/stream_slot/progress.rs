use super::super::super::super::{invalid, stream, FixedControlError};
use super::LegacyClosedVersion;

pub(super) fn check_header(
    header: &stream::LegacyStreamHeader,
    original: &LegacyClosedVersion,
) -> Result<(), FixedControlError> {
    if header
        .source_version()
        .is_none_or(|source| !source.same_job_source(original))
        || header.context_digest() != original.context_digest()
    {
        return Err(invalid());
    }
    Ok(())
}
