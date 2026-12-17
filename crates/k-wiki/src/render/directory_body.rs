use super::*;
impl Renderer {
    pub(super) fn render_directory_body(
        &self,
        bundle: &Bundle,
        bundle_index: &BundleIndex<'_>,
        directory: &Directory,
    ) -> Result<String, RenderError> {
        let body = sanitize_markdown(&directory.body_markdown, &HashMap::new(), &[])?;
        let mut sections = String::new();
        sections.push_str(&format!(
            "<section aria-labelledby=\"directory-body\"><h2 id=\"directory-body\">Overview</h2><div class=\"prose\">{body}</div></section>",
            body = body
        ));
        let child_links = self.child_links(bundle, bundle_index, directory)?;
        sections.push_str(&render_link_list_panel("Child directories", &child_links));

        let concepts = directory
            .concept_ids
            .iter()
            .filter_map(|concept_id| bundle_index.concepts.get(concept_id.as_str()).copied())
            .collect::<Vec<_>>();
        sections.push_str(&render_concept_cards(bundle, &concepts, &self.routes)?);
        if !directory.log_entries.is_empty() {
            let log = render_directory_log_entries(&directory.log_entries, &self.routes, bundle)?;
            sections.push_str(&log);
        }
        Ok(sections)
    }
}
