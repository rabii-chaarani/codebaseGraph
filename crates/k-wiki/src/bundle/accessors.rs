use super::*;
impl BundleEntry {
    pub fn frontmatter(&self) -> Option<&DocumentFrontmatter> {
        match &self.document.frontmatter_state {
            FrontmatterState::Parsed(frontmatter) => Some(frontmatter),
            FrontmatterState::Absent | FrontmatterState::Invalid => None,
        }
    }

    pub fn is_root_index(&self) -> bool {
        self.kind == BundleEntryKind::Index && self.source_path == ROOT_INDEX_PATH
    }
}
impl DocumentFrontmatter {
    pub fn line_for(&self, key: &str) -> Option<usize> {
        self.key_lines.get(key).copied()
    }

    pub fn first_key_line(&self) -> Option<usize> {
        self.key_lines.values().copied().min()
    }
}
