use super::*;
pub(super) fn normalize_link_path(
    base_directory: &str,
    raw_path: &str,
) -> Result<String, ResolvePathError> {
    let cleaned = raw_path.replace('\\', "/");
    let base = if cleaned.starts_with('/') {
        ""
    } else {
        base_directory
    };
    let mut parts = base
        .split('/')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>();
    for part in cleaned.split('/') {
        if part.is_empty() || part == "." {
            continue;
        }
        if part == ".." {
            if parts.pop().is_none() {
                return Err(ResolvePathError::Traversal);
            }
            continue;
        }
        parts.push(part);
    }

    Ok(parts.join("/"))
}
