use super::*;
pub(super) fn outbound(
    concept: &Concept,
    parsed_link: &ParsedLink,
    resolution: &LinkResolution,
    diagnostics: &mut Vec<Diagnostic>,
) -> Link {
    let (status, normalized_target_id) = classify(concept, parsed_link, resolution, diagnostics);
    Link {
        source_id: concept.id.clone(),
        raw_href: parsed_link.raw_href.clone(),
        normalized_target_id,
        fragment: parsed_link.fragment.clone(),
        status,
        context: parsed_link.context.clone(),
    }
}
fn warning(concept: &Concept, link: &ParsedLink, code: &str, message: &str) -> Diagnostic {
    Diagnostic::warning(code, concept.source_path.clone(), link.line, message)
}
fn classify(
    concept: &Concept,
    parsed_link: &ParsedLink,
    resolution: &LinkResolution,
    diagnostics: &mut Vec<Diagnostic>,
) -> (LinkStatus, Option<String>) {
    match resolution {
        LinkResolution::Resolved(target) => {
            (LinkStatus::Resolved, Some(target.route_id().to_owned()))
        }
        LinkResolution::External => (LinkStatus::External, None),
        LinkResolution::Broken { target, message } => {
            diagnostics.push(warning(concept, parsed_link, "broken_link", message));
            (
                LinkStatus::Broken,
                target.as_ref().map(|t| t.route_id().to_owned()),
            )
        }
        LinkResolution::Rejected { message } => {
            diagnostics.push(warning(concept, parsed_link, "rejected_link", message));
            (LinkStatus::Rejected, None)
        }
    }
}
