use super::*;
impl<'a> BundleIndex<'a> {
    pub(super) fn new(bundle: &'a Bundle) -> Result<Self, RenderError> {
        let mut index = Self::default();
        for directory in &bundle.directories {
            index.directories.insert(directory.path.as_str(), directory);
        }
        for concept in &bundle.concepts {
            index.add_concept(concept);
            index.record_timestamp(concept);
            index.record_links(concept);
        }
        index.sorted_concepts.sort_by(|a, b| a.id.cmp(&b.id));
        for group in index
            .concepts_by_type
            .values_mut()
            .chain(index.concepts_by_tag.values_mut())
        {
            group.sort_by(|a, b| a.id.cmp(&b.id));
        }
        index.record_logs(bundle);
        Ok(index)
    }
    pub(super) fn add_concept(&mut self, concept: &'a Concept) {
        self.sorted_concepts.push(concept);
        self.concepts.insert(concept.id.as_str(), concept);
        self.concepts_by_type
            .entry(concept.concept_type.as_str())
            .or_default()
            .push(concept);
        self.types.insert(concept.concept_type.as_str());
        for tag in &concept.tags {
            self.concepts_by_tag
                .entry(tag.as_str())
                .or_default()
                .push(concept);
            self.tags.insert(tag.as_str());
        }
    }
}
impl<'a> BundleIndex<'a> {
    pub(super) fn root_directory(&self) -> Option<&'a Directory> {
        self.directories.get("").copied()
    }

    pub(super) fn diagnostics(&self) -> Vec<RenderedDiagnostic> {
        self.derived_diagnostics.clone()
    }
}
