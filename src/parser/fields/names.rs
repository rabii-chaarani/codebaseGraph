use super::*;
pub(super) fn derived_name(node: Node<'_>, source_bytes: &[u8]) -> String {
    match node.kind() {
        "function_definition" | "function_declaration" | "field_declaration" | "declaration" => {
            declarator_name(node.child_by_field_name("declarator"), source_bytes)
        }
        "function_declarator" => declarator_name(Some(node), source_bytes),
        "type_declaration" => first_descendant(node, &["type_spec"])
            .and_then(|type_spec| type_spec.child_by_field_name("name"))
            .and_then(|name| node_text(name, source_bytes))
            .map(|value| clean_label(&value))
            .unwrap_or_default(),
        "module" | "subroutine" | "function" => statement_name(node, source_bytes),
        "module_field_func" | "type_def" => {
            direct_named_child_text(node, source_bytes, &["identifier"])
        }
        "package_clause" => {
            first_descendant_text(node, source_bytes, &["package_identifier", "identifier"])
        }
        _ => String::new(),
    }
}

fn statement_name(node: Node<'_>, source_bytes: &[u8]) -> String {
    let statement_type = match node.kind() {
        "module" => "module_statement",
        "subroutine" => "subroutine_statement",
        _ => "function_statement",
    };
    first_descendant(node, &[statement_type])
        .and_then(|statement| {
            statement
                .child_by_field_name("name")
                .or_else(|| first_descendant(statement, &["name"]))
        })
        .and_then(|name| node_text(name, source_bytes))
        .map(|value| clean_label(&value))
        .unwrap_or_else(|| direct_named_child_text(node, source_bytes, &["identifier"]))
}
