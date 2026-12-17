use super::*;
pub(super) fn resolve_link(
    index: &LinkIndex<'_>,
    current_concept_id: &str,
    source_directory: &str,
    source_fragments: &BTreeSet<String>,
    link: &ParsedLink,
) -> LinkResolution {
    let href = link.raw_href.trim();
    if let Some(result) = external_or_rejected(href) {
        return result;
    }
    let (path_part, fragment) = split_fragment(href);
    let slug = fragment.filter(|s| !s.is_empty()).map(slugify_fragment);
    let target = if path_part.is_empty() {
        concept_target(index.bundle_id, current_concept_id)
    } else {
        match resolve_target_path(
            index.bundle_id,
            source_directory,
            &path_part,
            index.concept_ids,
            index.directory_paths,
        ) {
            Ok(target) => target,
            Err(error) => return failed_target(error, href),
        }
    };
    check_fragment(index, source_fragments, href, target, slug)
}
pub(super) fn failed_target(error: ResolvePathError, href: &str) -> LinkResolution {
    match error {
        ResolvePathError::Traversal => LinkResolution::Rejected {
            message: format!("link `{href}` escapes the bundle root"),
        },
        ResolvePathError::Broken { target, message } => LinkResolution::Broken { target, message },
    }
}
