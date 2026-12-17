use super::*;
pub(super) fn concept_target(bundle_id: &str, id: &str) -> ResolvedTarget {
    ResolvedTarget::Concept {
        concept_id: id.to_owned(),
        route_id: concept_route_id(bundle_id, id),
    }
}
pub(super) fn directory_target(bundle_id: &str, path: &str) -> ResolvedTarget {
    ResolvedTarget::Directory {
        route_id: directory_route_id(bundle_id, path),
    }
}
