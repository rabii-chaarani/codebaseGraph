use super::*;
pub(super) fn walk_error(canonical_root: &Path, error: walkdir::Error) -> Diagnostic {
    let path = error
        .path()
        .and_then(|path| path.strip_prefix(canonical_root).ok())
        .map(path_to_source_path)
        .unwrap_or_else(|| ROOT_INDEX_PATH.to_owned());
    Diagnostic::error(
        "io_read_failed",
        path,
        None,
        format!(
            "could not read bundle directory: {}",
            error
                .io_error()
                .map(io_error_category)
                .unwrap_or("directory traversal error")
        ),
    )
}
pub(super) fn path_to_source_path(path: &Path) -> String {
    path.components()
        .filter_map(|component| match component {
            std::path::Component::Normal(segment) => Some(segment.to_string_lossy().into_owned()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("/")
}
