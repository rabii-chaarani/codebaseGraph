use super::*;
pub(super) fn context_relations(
    options: &GraphSearchRequest,
    semantic_relations: &[serde_json::Value],
) -> Vec<String> {
    let semantic_relations = semantic_relations
        .iter()
        .filter_map(serde_json::Value::as_str)
        .map(str::to_string)
        .collect::<Vec<_>>();
    match options.layer.as_str() {
        "hybrid" => {
            let mut relations = semantic_relations;
            for relation in syntax_context_relations() {
                if !relations.contains(&relation) {
                    relations.push(relation);
                }
            }
            relations
        }
        _ => semantic_relations,
    }
}

pub(super) fn syntax_context_relations() -> Vec<String> {
    ["SyntaxChild", "EvidencedBy", "DerivedFrom"]
        .into_iter()
        .map(str::to_string)
        .collect()
}
