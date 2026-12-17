use super::{LanguageProfile, ProfileSet};

impl ProfileSet {
    pub(crate) fn language_for_path(&self, path: &std::path::Path) -> Option<String> {
        path.extension()
            .and_then(|extension| extension.to_str())
            .and_then(|extension| {
                let suffix = format!(".{}", extension.to_lowercase());
                self.suffix_to_language.get(&suffix)
            })
            .cloned()
    }

    pub(crate) fn profile_for_language(&self, language: &str) -> Option<&LanguageProfile> {
        self.by_language.get(language)
    }

    pub(crate) fn selected_profiles(
        &self,
        languages: &std::collections::BTreeSet<String>,
    ) -> Vec<LanguageProfile> {
        languages
            .iter()
            .filter_map(|language| self.by_language.get(language).cloned())
            .collect()
    }
}
