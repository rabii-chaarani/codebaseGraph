use super::{
    descendant::pattern_may_match_descendant, exclusion::patterns_prove_directory_excluded,
    generated::is_generated_directory, pattern::normalize_relative_path, SourceSelection,
};

impl SourceSelection<'_> {
    /// Prune only directories proven to contain no eligible descendants.
    pub(crate) fn should_descend(&self, relative: &str) -> bool {
        let relative = normalize_relative_path(relative);
        if relative.is_empty() || self.has_hard_excluded_part(&relative) {
            return false;
        }
        let eligible = if self.include_patterns.is_empty() {
            !is_generated_directory(&relative)
        } else {
            self.include_patterns
                .iter()
                .any(|pattern| pattern_may_match_descendant(&relative, pattern))
        };
        eligible
            && !patterns_prove_directory_excluded(&relative, self.ignore_patterns)
            && !patterns_prove_directory_excluded(&relative, self.exclude_patterns)
    }
}
