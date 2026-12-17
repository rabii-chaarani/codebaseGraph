use super::{
    generated::is_generated_path,
    pattern::{matches_any_pattern, normalize_relative_path},
    SourceSelection,
};
impl SourceSelection<'_> {
    /// Returns whether a relative path is an eligible source file.
    pub(crate) fn includes_file(&self, relative: &str) -> bool {
        let relative = normalize_relative_path(relative);
        if relative.is_empty() || self.has_hard_excluded_part(&relative) {
            return false;
        }

        let explicitly_included = matches_any_pattern(&relative, self.include_patterns);
        if !self.include_patterns.is_empty() && !explicitly_included {
            return false;
        }
        if is_generated_path(&relative) && !explicitly_included {
            return false;
        }
        !matches_any_pattern(&relative, self.ignore_patterns)
            && !matches_any_pattern(&relative, self.exclude_patterns)
    }
}
