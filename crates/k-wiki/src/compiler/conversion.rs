use super::*;
impl DirectoryDraft {
    pub(super) fn into_directory(self, path: String) -> Directory {
        Directory {
            path,
            title: self.title.unwrap_or_default(),
            description: self.description,
            index_source: self.index_source,
            body_markdown: self.body_markdown,
            child_directories: self.child_directories.into_iter().collect(),
            concept_ids: self.concept_ids.into_iter().collect(),
            log_entries: self.log_entries,
        }
    }
}
impl ResolvedTarget {
    pub(super) fn route_id(&self) -> &str {
        match self {
            Self::Concept { route_id, .. } | Self::Directory { route_id } => route_id,
        }
    }
}
