use super::fields::{declarator_matches, field_type_matches};
use super::{SyntaxNode, Value};

pub(super) fn matches(rule: &str, node: &SyntaxNode, ancestors: &[String]) -> bool {
    let normalized = rule.trim().to_lowercase();
    if let Some(expected) = normalized.strip_prefix("inside ") {
        return ancestors
            .iter()
            .any(|ancestor| context_name_matches(ancestor, expected));
    }
    if let Some(expected_type) = normalized.strip_prefix("type is ") {
        return field_type_matches(node, "type", expected_type);
    }
    if let Some(field_name) = normalized.strip_prefix("has ") {
        return node
            .fields
            .get(field_name)
            .and_then(Value::as_str)
            .is_some_and(|value| !value.is_empty());
    }
    declarator_matches(&normalized, node)
}

fn context_name_matches(node_type: &str, expected: &str) -> bool {
    match expected {
        "impl" => node_type == "impl_item",
        "class" => matches!(node_type, "class_specifier" | "struct_specifier"),
        value => node_type == value,
    }
}
