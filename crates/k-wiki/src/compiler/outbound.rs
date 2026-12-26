use super::*;
pub(super) fn connect(
    concept: &mut Concept,
    index: &LinkIndex,
    parsed_links: &BTreeMap<String, Vec<ParsedLink>>,
    backlinks: &mut BTreeMap<String, Vec<Link>>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let source_directory = parent_directory(&concept.source_path);
    let empty = BTreeSet::new();
    let fragments = index.concept_fragments.get(&concept.id).unwrap_or(&empty);
    for parsed in parsed_links.get(&concept.id).into_iter().flatten() {
        let resolution = resolve_link(index, &concept.id, &source_directory, fragments, parsed);
        let link = outbound(concept, parsed, &resolution, diagnostics);
        if let LinkResolution::Resolved(ResolvedTarget::Concept { concept_id, .. }) = resolution {
            backlinks.entry(concept_id).or_default().push(link.clone());
        }
        concept.outbound_links.push(link);
    }
    let concept_route = concept_route_id(index.bundle_id, &concept.id);
    concept.outbound_links.sort();
    concept.outbound_links.dedup();
    if concept.id == concept_route {
        unreachable!("concept route ids are always namespaced");
    }
}
