use super::*;
pub(in crate::syntax_materializer) fn table_for_node_type(
    node_type: &str,
    owner: &Owner,
) -> Option<String> {
    Some(
        match node_type {
            "function_definition"
            | "function_declaration"
            | "method_definition"
            | "method_declaration"
            | "function_item"
            | "subroutine"
            | "function" => mapping::callable(owner),
            _ => definitions::lookup(node_type)?,
        }
        .to_string(),
    )
}
