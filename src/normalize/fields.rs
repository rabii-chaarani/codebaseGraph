use super::{SyntaxNode, Value};

pub(super) fn declarator_matches(normalized: &str, node: &SyntaxNode) -> bool {
    if normalized == "qualified declarator" {
        return field_descendant_has(node, "declarator", "qualified_identifier");
    }
    if normalized == "function declarator" {
        return field_type_matches(node, "declarator", "function_declarator")
            || field_descendant_has(node, "declarator", "function_declarator");
    }
    false
}

pub(super) fn field_type_matches(node: &SyntaxNode, field_name: &str, expected_type: &str) -> bool {
    node.fields
        .get("_field_types")
        .and_then(Value::as_object)
        .and_then(|values| values.get(field_name))
        .and_then(Value::as_str)
        .is_some_and(|value| value == expected_type)
}

fn field_descendant_has(node: &SyntaxNode, field_name: &str, expected_type: &str) -> bool {
    node.fields
        .get("_field_descendant_types")
        .and_then(Value::as_object)
        .and_then(|values| values.get(field_name))
        .and_then(Value::as_array)
        .is_some_and(|values| {
            values
                .iter()
                .filter_map(Value::as_str)
                .any(|value| value == expected_type)
        })
}
