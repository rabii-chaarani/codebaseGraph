use super::pattern::normalize_relative_pattern;

pub(super) fn pattern_may_match_descendant(directory: &str, pattern: &str) -> bool {
    let pattern = normalize_relative_pattern(pattern);
    if !super::pattern::is_active(&pattern) {
        return false;
    }
    if pattern.ends_with('/') {
        return overlaps(directory, pattern.trim_end_matches('/'));
    }
    if !pattern.contains('/') {
        return true;
    }
    match pattern.find(['*', '?']) {
        Some(index) => {
            let prefix = pattern[..index].trim_end_matches('/');
            directory.starts_with(prefix) || overlaps(directory, prefix)
        }
        None => overlaps(directory, &pattern),
    }
}

fn overlaps(directory: &str, base: &str) -> bool {
    directory == base
        || base.starts_with(&format!("{directory}/"))
        || directory.starts_with(&format!("{base}/"))
}
