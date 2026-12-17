pub(super) fn default_string(value: &mut String, default: &str) {
    let normalized = value.trim();
    *value = if normalized.is_empty() {
        default.to_string()
    } else {
        normalized.to_string()
    };
}

pub(super) fn normalized_optional_string(value: Option<String>) -> Option<String> {
    value
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

pub(super) fn normalize_paths(paths: &mut Vec<String>) {
    for path in paths.iter_mut() {
        *path = path.trim().trim_start_matches("./").replace('\\', "/");
    }
    paths.retain(|path| !path.is_empty());
    paths.sort();
    paths.dedup();
}
