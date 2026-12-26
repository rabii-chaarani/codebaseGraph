use super::*;
pub(super) fn ensure_directory_chain(
    path: &str,
    directories: &mut BTreeMap<String, DirectoryDraft>,
) {
    for scope in ancestor_directories(path) {
        directories.entry(scope).or_default();
    }
}

pub(super) fn add_directory_hierarchy(directories: &mut BTreeMap<String, DirectoryDraft>) {
    let paths = directories.keys().cloned().collect::<Vec<_>>();
    for path in paths {
        if path.is_empty() {
            continue;
        }
        let parent = parent_directory(&path);
        if let Some(entry) = directories.get_mut(&parent) {
            entry.child_directories.insert(path.clone());
        }
    }
}

pub(super) fn ancestor_directories(path: &str) -> Vec<String> {
    let mut scopes = Vec::new();
    let mut current = Some(path.to_string());
    while let Some(scope) = current.take() {
        scopes.push(scope.clone());
        if scope.is_empty() {
            break;
        }
        current = Some(parent_directory(&scope));
    }
    scopes.reverse();
    scopes
}
