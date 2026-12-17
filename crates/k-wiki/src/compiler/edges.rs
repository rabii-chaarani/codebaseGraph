use super::*;
pub(super) fn resolve_bundle_links(
    bundle_id: &str,
    bundle: &mut Bundle,
    directories: &BTreeMap<String, DirectoryDraft>,
    parsed_links: &BTreeMap<String, Vec<ParsedLink>>,
    concept_fragments: &BTreeMap<String, BTreeSet<String>>,
    directory_fragments: &BTreeMap<String, BTreeSet<String>>,
) {
    let concept_ids = bundle
        .concepts
        .iter()
        .map(|concept| concept.id.clone())
        .collect::<BTreeSet<_>>();
    let directory_paths = directories.keys().cloned().collect::<BTreeSet<_>>();

    let link_index = LinkIndex {
        bundle_id,
        concept_ids: &concept_ids,
        directory_paths: &directory_paths,
        concept_fragments,
        directory_fragments,
    };

    let backlinks = collect_edges(bundle, &link_index, parsed_links);
    attach_backlinks(bundle, backlinks);
}
fn attach_backlinks(bundle: &mut Bundle, mut backlinks: BTreeMap<String, Vec<Link>>) {
    for concept in &mut bundle.concepts {
        concept.backlinks = backlinks.remove(&concept.id).unwrap_or_default();
        concept.backlinks.sort();
        concept.backlinks.dedup();
    }
}
fn collect_edges(
    bundle: &mut Bundle,
    link_index: &LinkIndex,
    parsed_links: &BTreeMap<String, Vec<ParsedLink>>,
) -> BTreeMap<String, Vec<Link>> {
    let mut backlinks = BTreeMap::new();
    for concept in &mut bundle.concepts {
        connect(
            concept,
            link_index,
            parsed_links,
            &mut backlinks,
            &mut bundle.diagnostics,
        );
    }
    backlinks
}
