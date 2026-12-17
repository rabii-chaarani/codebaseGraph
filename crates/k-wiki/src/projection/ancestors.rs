use super::*;
pub(super) fn ancestor_directories(scope_path: &str) -> BTreeSet<String> {
    let mut ancestors = BTreeSet::new();
    ancestors.insert(String::new());

    let trimmed = scope_path.trim_matches('/');
    if trimmed.is_empty() {
        return ancestors;
    }

    let mut current = String::new();
    for segment in trimmed.split('/') {
        if !current.is_empty() {
            current.push('/');
        }
        current.push_str(segment);
        ancestors.insert(current.clone());
    }

    ancestors
}
