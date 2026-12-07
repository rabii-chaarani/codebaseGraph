use super::StagingIssue;

pub(super) fn validate(before: &[u8], after: &[u8]) -> Result<(), StagingIssue> {
    if before.iter().chain(after).any(|byte| !byte.is_ascii()) {
        return Err(StagingIssue::Unknown);
    }
    Ok(())
}
