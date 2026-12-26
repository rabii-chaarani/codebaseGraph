use super::*;
pub(super) fn normalize_relative_path(path: &str) -> String {
    path.replace('\\', "/").trim_start_matches("./").to_string()
}

pub(super) fn is_named_source(path: &str, file_name: &str) -> bool {
    path == file_name || path.ends_with(&format!("/{file_name}"))
}

pub(super) fn parent_scope_for_source(path: &str) -> String {
    let path = Path::new(path);
    path.parent().map(path_to_scope).unwrap_or_default()
}

pub(super) fn ancestor_directories_for_source(path: &str) -> BTreeSet<String> {
    let parent_scope = parent_scope_for_source(path);
    ancestor_directories(&parent_scope)
}

pub(super) fn path_to_scope(path: &Path) -> String {
    path.components()
        .map(|component| component.as_os_str().to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join("/")
}
