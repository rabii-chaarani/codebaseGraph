use super::{StagingIssue, StagingProfile};

pub(in crate::storage::maintenance::legacy::staging::connector) fn validate_relation(
    profile: StagingProfile,
) -> Result<(), StagingIssue> {
    let target = profile.table >= 87;
    let relation = profile
        .table
        .checked_sub(if target { 87 } else { 62 })
        .filter(|index| *index < 25)
        .ok_or(StagingIssue::Unknown)?;
    if (!target && (profile.from >= 37 || profile.to != 37 + relation))
        || (target && (profile.from != 37 + relation || profile.to >= 37))
    {
        return Err(StagingIssue::Unknown);
    }
    Ok(())
}
