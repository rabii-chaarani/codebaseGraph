use super::*;
impl Renderer {
    pub(super) fn child_links(
        &self,
        bundle: &Bundle,
        bundle_index: &BundleIndex,
        directory: &Directory,
    ) -> Result<Vec<LinkItem>, RenderError> {
        let mut child_links = Vec::new();
        for child in &directory.child_directories {
            let route = self.routes.directory(&bundle.id, child)?;
            let label = bundle_index
                .directories
                .get(child.as_str())
                .map(|directory| {
                    if directory.title.is_empty() {
                        child.as_str()
                    } else {
                        directory.title.as_str()
                    }
                })
                .unwrap_or(child.as_str());
            child_links.push(LinkItem::new(label, &route.route));
        }
        Ok(child_links)
    }
}
