use super::StagingIssue;
use std::path::{Component, Path};

pub(super) fn check(bytes: &[u8]) -> Result<(), StagingIssue> {
    let path = std::str::from_utf8(bytes).map_err(|_| StagingIssue::Unknown)?;
    if path.is_empty()
        || path.as_bytes().iter().any(|byte| matches!(byte, 0 | b'\\'))
        || path.split('/').any(str::is_empty)
        || !Path::new(path)
            .components()
            .all(|part| matches!(part, Component::Normal(_)))
    {
        return Err(StagingIssue::Unknown);
    }
    Ok(())
}
