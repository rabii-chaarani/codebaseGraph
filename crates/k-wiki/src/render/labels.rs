use super::*;
impl Breadcrumb {
    pub(super) fn link(label: impl Into<String>, href: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            href: Some(href.into()),
        }
    }

    pub(super) fn current(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            href: None,
        }
    }
}

impl LinkItem {
    pub(super) fn new(label: impl Into<String>, href: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            href: href.into(),
        }
    }
}

impl LinkTarget {
    pub(super) fn href(href: impl Into<String>) -> Self {
        Self { href: href.into() }
    }
}

impl Renderer {
    pub(super) fn page_breadcrumbs(
        &self,
        bundle: &Bundle,
        label: &str,
    ) -> Result<Vec<Breadcrumb>, RenderError> {
        let mut crumbs = self.bundle_breadcrumbs(bundle)?;
        crumbs.push(Breadcrumb::current(label));
        Ok(crumbs)
    }
}
