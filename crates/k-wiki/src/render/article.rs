use super::*;
impl Renderer {
    pub(super) fn article(
        &self,
        bundle: &Bundle,
        bundle_index: &BundleIndex,
        concept: &Concept,
    ) -> Result<String, RenderError> {
        let rendered_body = self.render_concept_body(bundle, bundle_index, concept)?;
        let citations = render_citations(&concept.citations);
        let backlinks = render_backlinks(bundle, bundle_index, concept, &self.routes)?;
        let source_context = self.source_context(bundle, concept)?;
        let diagnostics = render_concept_diagnostics(bundle, bundle_index, concept, &self.routes)?;
        let metadata = render_concept_metadata(concept);
        Ok(format!(
            "<article><header class=\"hero\"><p class=\"eyebrow\">{concept_type}</p><h1>{title}</h1><p>{description}</p></header>{metadata}<section aria-labelledby=\"concept-body\"><h2 id=\"concept-body\">Body</h2><div class=\"prose\">{body}</div></section>{citations}{backlinks}{source_context}{diagnostics}</article>",
            concept_type = escape_html(&concept.concept_type),
            title = escape_html(concept.display_title()),
            description = escape_html(concept.description.as_deref().unwrap_or("Published concept page.")),
            metadata = metadata,
            body = rendered_body,
            citations = citations,
            backlinks = backlinks,
            source_context = source_context,
            diagnostics = diagnostics,
        ))
    }
    pub(super) fn source_context(
        &self,
        bundle: &Bundle,
        concept: &Concept,
    ) -> Result<String, RenderError> {
        let source_directory = self
            .routes
            .concept_source_directory(&bundle.id, &concept.id)?;
        Ok(format!(
            "<section aria-labelledby=\"source-context\"><h2 id=\"source-context\">Source context</h2><dl class=\"metadata\"><div><dt>Source path</dt><dd><code>{source_path}</code></dd></div><div><dt>Browse directory</dt><dd><a href=\"{directory_href}\">{directory_label}</a></dd></div></dl></section>",
            source_path = escape_html(&concept.source_path),
            directory_href = escape_html(&source_directory.route),
            directory_label = escape_html(&display_directory_path(&concept_parent_path(&concept.id))),
        ))
    }
}
