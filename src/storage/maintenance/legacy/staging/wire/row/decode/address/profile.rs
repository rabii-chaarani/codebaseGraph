use super::super::super::super::super::{staging_profile, StagingIssue, StagingProfile};
use super::super::super::super::number::get64;
use super::super::super::STAGING_ROW_BYTES;

pub(super) fn decode(bytes: &[u8; STAGING_ROW_BYTES]) -> Result<StagingProfile, StagingIssue> {
    let len = usize::from(bytes[12]);
    if len == 0 || bytes[32 + len..287].iter().any(|byte| *byte != 0) {
        return Err(StagingIssue::Unknown);
    }
    let profile = staging_profile(&bytes[32..32 + len]).ok_or(StagingIssue::Unknown)?;
    if bytes[8..12]
        != [
            profile.kind.wire_code(),
            profile.table,
            profile.from,
            profile.to,
        ]
        || get64(&bytes[16..]) != profile.chunk
    {
        return Err(StagingIssue::Unknown);
    }
    Ok(profile)
}
