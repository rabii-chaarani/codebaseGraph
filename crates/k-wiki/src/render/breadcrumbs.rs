use super::*;
impl Renderer {
    fn bundle_breadcrumbs(&self, bundle: &Bundle) -> Result<Vec<Breadcrumb>, RenderError> {
        Ok(vec![
            Breadcrumb::link("Home", &self.routes.home().route),
            Breadcrumb::link(&bundle.title, &self.routes.bundle(&bundle.id)?.route),
        ])
    }

    pub(super) fn directory_breadcrumbs(
        &self,
        bundle: &Bundle,
        directory: &Directory,
    ) -> Result<Vec<Breadcrumb>, RenderError> {
        let mut breadcrumbs = self.bundle_breadcrumbs(bundle)?;

        let segments = split_logical_path(&directory.path)?;
        let mut current = Vec::new();
        for (index, segment) in segments.iter().enumerate() {
            current.push(segment.as_str());
            let joined = current.join("/");
            let crumb = if index + 1 == segments.len() {
                Breadcrumb::current(segment)
            } else {
                Breadcrumb::link(segment, &self.routes.directory(&bundle.id, &joined)?.route)
            };
            breadcrumbs.push(crumb);
        }
        Ok(breadcrumbs)
    }

    pub(super) fn concept_breadcrumbs(
        &self,
        bundle: &Bundle,
        concept: &Concept,
    ) -> Result<Vec<Breadcrumb>, RenderError> {
        let mut breadcrumbs = self.bundle_breadcrumbs(bundle)?;

        let parent = concept_parent_path(&concept.id);
        if !parent.is_empty() {
            breadcrumbs.push(Breadcrumb::link(
                display_directory_path(&parent),
                &self.routes.directory(&bundle.id, &parent)?.route,
            ));
        }
        breadcrumbs.push(Breadcrumb::current(concept.display_title()));
        Ok(breadcrumbs)
    }
}
