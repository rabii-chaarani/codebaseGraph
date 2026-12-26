use super::*;
pub(super) fn classify_entry(source_path: &str) -> BundleEntryKind {
    if source_path.ends_with("/index.md") || source_path == ROOT_INDEX_PATH {
        BundleEntryKind::Index
    } else if source_path.ends_with("/log.md") || source_path == "log.md" {
        BundleEntryKind::Log
    } else {
        BundleEntryKind::Concept
    }
}
