use super::*;
pub(super) fn check_fragment(
    index: &LinkIndex,
    source_fragments: &BTreeSet<String>,
    href: &str,
    target: ResolvedTarget,
    normalized_fragment: Option<String>,
) -> LinkResolution {
    if let Some(fragment) = normalized_fragment {
        let found = match &target {
            ResolvedTarget::Concept { concept_id, .. } => index
                .concept_fragments
                .get(concept_id)
                .map(|fragments| fragments.contains(&fragment))
                .unwrap_or_else(|| source_fragments.contains(&fragment)),
            ResolvedTarget::Directory { route_id } => directory_path_from_route(route_id)
                .and_then(|path| index.directory_fragments.get(path))
                .map(|fragments| fragments.contains(&fragment))
                .unwrap_or(false),
        };

        if !found {
            return LinkResolution::Broken {
                target: Some(target),
                message: format!("link `{href}` points to missing fragment `{fragment}`"),
            };
        }
    }

    LinkResolution::Resolved(target)
}
