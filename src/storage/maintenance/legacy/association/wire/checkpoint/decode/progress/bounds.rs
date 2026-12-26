use super::{LegacyIssue, Progress, Stage};

pub(super) fn verify(progress: &Progress, manifest_len: u64) -> Result<(), LegacyIssue> {
    if progress.stage != Stage::Catalog
        && (progress.files.start >= progress.files.end
            || progress.files.end > manifest_len
            || progress.next <= progress.files.start
            || progress.next >= progress.files.end
            || progress.count > 0 && progress.previous.is_none())
    {
        return Err(LegacyIssue::Unknown);
    }
    Ok(())
}
