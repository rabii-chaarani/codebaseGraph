use super::names::{normalize_markdown_file_name, reject_reserved_target};
use super::segments::normalize_relative_path;
use super::*;
pub(super) fn resolve_page_target(
    bundle_root: &Path,
    page_path: &str,
) -> Result<ResolvedPageTarget, AuthoringError> {
    let mut segments = normalize_relative_path(page_path, true)?;
    let last = segments
        .pop()
        .ok_or_else(|| AuthoringError::invalid_request("page path must not be blank"))?;
    let file_name = normalize_markdown_file_name(&last)?;
    segments.push(file_name);
    let display_path = segments.join("/");
    reject_reserved_target(&display_path)?;
    let absolute_path = resolve_path_within_root(bundle_root, &display_path, true)?;
    Ok(ResolvedPageTarget {
        absolute_path,
        display_path,
    })
}
