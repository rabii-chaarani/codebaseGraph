use super::pattern::normalize_relative_pattern;
pub(super) fn patterns_prove_directory_excluded(directory: &str, patterns: &[String]) -> bool {
    patterns
        .iter()
        .map(|pattern| pattern.trim())
        .any(|pattern| {
            if !super::pattern::is_active(pattern) {
                return false;
            }
            let normalized = normalize_relative_pattern(pattern);
            if normalized.ends_with('/') {
                let base = normalized.trim_end_matches('/');
                return directory == base;
            }
            if let Some(base) = normalized.strip_suffix("/**") {
                return directory == base;
            }
            false
        })
}

impl super::SourceSelection<'_> {
    pub(super) fn has_hard_excluded_part(&self, relative: &str) -> bool {
        relative
            .split('/')
            .any(|part| self.excluded_parts.contains(part))
    }
}
