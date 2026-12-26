use super::*;
impl BundleDependencyIndex {
    pub fn from_bundle(bundle: &Bundle) -> Self {
        let concept_sources = bundle
            .concepts
            .iter()
            .map(|concept| {
                let outgoing_targets = concept
                    .outbound_links
                    .iter()
                    .filter_map(|link| link.normalized_target_id.clone())
                    .collect::<BTreeSet<_>>();

                (
                    normalize_relative_path(&concept.source_path),
                    ConceptDependency {
                        concept_id: concept.id.clone(),
                        source_path: normalize_relative_path(&concept.source_path),
                        search_document: concept.id.clone(),
                        outgoing_targets,
                        ancestor_directories: ancestor_directories_for_source(&concept.source_path),
                    },
                )
            })
            .collect();

        Self { concept_sources }
    }

    pub fn invalidate_paths<'a>(
        &self,
        changed_paths: impl IntoIterator<Item = &'a str>,
    ) -> BundleInvalidation {
        let mut invalidation = BundleInvalidation::default();

        for path in changed_paths {
            let path = normalize_relative_path(path);

            if let Some(concept) = self.concept_sources.get(&path) {
                invalidation.record_concept(concept);
            } else if is_named_source(&path, "index.md") {
                invalidation
                    .directory_pages
                    .extend(ancestor_directories_for_source(&path));
            } else if is_named_source(&path, "log.md") {
                invalidation
                    .history_pages
                    .insert(parent_scope_for_source(&path));
                invalidation.aggregate_history = true;
            }
        }

        invalidation
    }
}
