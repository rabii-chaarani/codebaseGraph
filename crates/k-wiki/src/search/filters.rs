use super::*;
impl SearchFilters {
    pub(super) fn from_query(query: &SearchQuery) -> Self {
        Self {
            bundle: query.bundle.as_deref().map(normalize_text),
            concept_type: query.concept_type.as_deref().map(normalize_text),
            tags: query.tags.iter().map(|tag| normalize_text(tag)).collect(),
        }
    }

    pub(super) fn matches(&self, document: &SearchDocument) -> bool {
        if let Some(bundle) = &self.bundle {
            if normalize_text(&document.bundle_id) != *bundle {
                return false;
            }
        }

        if let Some(concept_type) = &self.concept_type {
            if normalize_text(&document.concept_type) != *concept_type {
                return false;
            }
        }

        if self.tags.is_empty() {
            return true;
        }

        let tags = document
            .tags
            .iter()
            .map(|tag| normalize_text(tag))
            .collect::<BTreeSet<_>>();
        self.tags.iter().all(|tag| tags.contains(tag))
    }
}
