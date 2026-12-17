use super::*;
impl Draft {
    pub(super) fn concept(&mut self, bundle: &mut Bundle, document: SourceDocument, path: String) {
        let concept_id = concept_id_from_source_path(&path);
        self.record_directory(&path, &concept_id);
        if self.concept_links.contains_key(&concept_id) {
            bundle.diagnostics.push(Diagnostic::warning(
                "duplicate_concept_id",
                path,
                None,
                format!("concept id `{concept_id}` is defined more than once"),
            ));
            return;
        }

        let parsed = parse_markdown(&document.body_markdown);
        self.concept_fragments
            .insert(concept_id.clone(), parsed.fragments);
        self.concept_links.insert(concept_id.clone(), parsed.links);

        bundle.concepts.push(make_concept(
            concept_id,
            bundle.id.clone(),
            path,
            document,
            parsed.headings,
            parsed.citations,
        ));
    }
}
fn make_concept(
    concept_id: String,
    id: String,
    path: String,
    document: SourceDocument,
    headings: Vec<Heading>,
    citations: Vec<Citation>,
) -> Concept {
    Concept {
        id: concept_id,
        bundle_id: id,
        source_path: path,
        concept_type: document
            .concept_type
            .unwrap_or_else(|| "concept".to_string()),
        title: document.title,
        description: document.description,
        resource: document.resource,
        tags: document.tags,
        timestamp: document.timestamp,
        extensions: document.extensions,
        body_markdown: document.body_markdown,
        headings,
        outbound_links: Vec::new(),
        backlinks: Vec::new(),
        citations,
    }
}
impl Draft {
    fn record_directory(&mut self, path: &str, concept_id: &str) {
        let directory_path = parent_directory(path);
        ensure_directory_chain(&directory_path, &mut self.directories);
        self.directories
            .entry(directory_path)
            .or_default()
            .concept_ids
            .insert(concept_id.to_owned());
    }
}
