use super::*;
pub(in crate::syntax_materializer) fn default_relation_allowed(
    edge_type: &str,
    source: &str,
    target: &str,
) -> bool {
    match edge_type {
        "Imports" => imports::allows(source, target),
        "References" => references::allows(source, target),
        "Calls" => calls::allows(source, target),
        "ResolvesTo" => resolves::allows(source, target),
        "Documents" => documents::allows(source, target),
        "EvidencedBy" => evidence::allows(source, target),
        _ => true,
    }
}
