use super::{NativeSyntaxArena, Owner, TreeNodeRef};
use serde_json::{Map, Value};

#[derive(Clone)]
pub(super) struct Capture {
    pub(super) capture_name: String,
    pub(super) node_type: String,
    pub(super) label: String,
    pub(super) text: String,
    pub(super) line_start: Option<i64>,
    pub(super) line_end: Option<i64>,
    pub(super) byte_start: Option<i64>,
    pub(super) byte_end: Option<i64>,
    pub(super) fields: Vec<String>,
}
mod tree;
pub(super) use tree::{json_field_label, should_derive_root_module, tree_capture};
mod label;
pub(super) use label::tree_label;
mod value;
pub(super) use value::json_value_label;
mod children;
pub(super) use children::semantic_child_ids;
mod imports;
pub(super) use imports::import_label;
mod assignment;
pub(super) use assignment::{assignment_target_label, call_value_child};
mod target;
pub(super) use target::assignment_target_table;

mod python;
mod traverse;
use traverse::should_traverse_child;
mod definitions;
mod expressions;
mod mapping;
mod node_mapping;
mod prefix;
mod references;
mod symbols;
pub(super) use mapping::table_for_capture;
pub(super) use node_mapping::table_for_node_type;
pub(super) fn parameter_child_ids(
    nodes: &NativeSyntaxArena<'_>,
    function_node: TreeNodeRef<'_>,
) -> Vec<usize> {
    function_node
        .children
        .iter()
        .filter_map(|child_id| nodes.get_node(*child_id))
        .filter(|child| child.node_type() == "parameters")
        .flat_map(|parameters| parameters.children.iter().copied())
        .filter(|child_id| {
            nodes.get_node(*child_id).is_some_and(|child| {
                matches!(
                    child.node_type(),
                    "identifier" | "typed_parameter" | "default_parameter" | "parameter"
                )
            })
        })
        .collect()
}

pub(super) fn parameter_label(node: TreeNodeRef<'_>) -> String {
    let label = tree_label(node);
    label
        .split_once(':')
        .map(|(left, _)| left)
        .unwrap_or(label.as_str())
        .split_once('=')
        .map(|(left, _)| left)
        .unwrap_or_else(|| {
            label
                .split_once(':')
                .map(|(left, _)| left)
                .unwrap_or(label.as_str())
        })
        .trim()
        .trim_start_matches('*')
        .to_string()
}

pub(super) fn parameter_capture(node: TreeNodeRef<'_>, language: &str) -> Capture {
    if language != "python" {
        let mut capture = tree_capture(node);
        capture.capture_name = "parameter".to_string();
        capture.label = parameter_label(node);
        return capture;
    }
    Capture {
        capture_name: String::new(),
        node_type: "arg".to_string(),
        label: parameter_label(node),
        text: node.text().to_string(),
        line_start: node.line_start(),
        line_end: node.line_end(),
        byte_start: node.byte_start(),
        byte_end: node.byte_end(),
        fields: vec!["arg".to_string()],
    }
}

pub(super) fn parameter_annotation_label(
    nodes: &NativeSyntaxArena<'_>,
    node: TreeNodeRef<'_>,
) -> Option<String> {
    json_field_label(node, "annotation").or_else(|| {
        node.children
            .iter()
            .filter_map(|child_id| nodes.get_node(*child_id))
            .find(|child| {
                matches!(
                    child.node_type(),
                    "type" | "type_identifier" | "qualified_type" | "annotation"
                )
            })
            .map(tree_label)
            .filter(|label| !label.is_empty())
    })
}

pub(super) fn parameter_annotation_capture(
    nodes: &NativeSyntaxArena<'_>,
    node: TreeNodeRef<'_>,
    language: &str,
) -> Option<Capture> {
    if language == "python" {
        if let Some(type_child) = first_child_with_type(nodes, node, &["type", "type_identifier"]) {
            return Some(tree_capture(type_child));
        }
        return json_field_label(node, "annotation").map(|label| Capture {
            capture_name: String::new(),
            node_type: "type".to_string(),
            label,
            text: node.text().to_string(),
            line_start: node.line_start(),
            line_end: node.line_end(),
            byte_start: node.byte_start(),
            byte_end: node.byte_end(),
            fields: vec!["id".to_string()],
        });
    }
    parameter_annotation_label(nodes, node).map(|label| Capture {
        capture_name: String::new(),
        node_type: "type_annotation".to_string(),
        label,
        text: node.text().to_string(),
        line_start: node.line_start(),
        line_end: node.line_end(),
        byte_start: node.byte_start(),
        byte_end: node.byte_end(),
        fields: Vec::new(),
    })
}

pub(super) fn return_type_capture(
    nodes: &NativeSyntaxArena<'_>,
    function_node: TreeNodeRef<'_>,
    language: &str,
) -> Option<Capture> {
    if language == "python" {
        return first_child_with_type(nodes, function_node, &["type", "type_identifier"])
            .map(tree_capture);
    }
    json_field_label(function_node, "return_type")
        .or_else(|| json_field_label(function_node, "returns"))
        .map(|label| Capture {
            capture_name: "return_type".to_string(),
            node_type: "return_type".to_string(),
            label,
            text: function_node.text().to_string(),
            line_start: function_node.line_start(),
            line_end: function_node.line_end(),
            byte_start: function_node.byte_start(),
            byte_end: function_node.byte_end(),
            fields: Vec::new(),
        })
}

pub(super) fn first_child_with_type<'a>(
    nodes: &'a NativeSyntaxArena<'_>,
    node: TreeNodeRef<'_>,
    node_types: &[&str],
) -> Option<TreeNodeRef<'a>> {
    node.children.iter().find_map(|child_id| {
        let child = nodes.get_node(*child_id)?;
        if node_types
            .iter()
            .any(|node_type| child.node_type() == *node_type)
        {
            Some(child)
        } else {
            None
        }
    })
}

pub(super) fn fortran_literal_capture(
    nodes: &NativeSyntaxArena<'_>,
    node: TreeNodeRef<'_>,
) -> Option<Capture> {
    if node.node_type() != "intrinsic_type" {
        return None;
    }
    let parent = node
        .parent_id
        .and_then(|parent_id| nodes.get_node(parent_id))?;
    if parent.node_type() != "variable_declaration" {
        return None;
    }
    Some(Capture {
        capture_name: String::new(),
        node_type: "integer".to_string(),
        label: parent.text().to_string(),
        text: parent.text().to_string(),
        line_start: node.line_start(),
        line_end: node.line_end(),
        byte_start: node.byte_start(),
        byte_end: node.byte_end(),
        fields: Vec::new(),
    })
}

pub(super) fn parser_like_metadata_capture(
    node: TreeNodeRef<'_>,
    field_name: &str,
) -> Option<Capture> {
    let metadata = node.field_value(field_name)?;
    let object = metadata.as_object()?;
    let node_type_value = object.get("type")?;
    let node_type = metadata_value_label(node_type_value)?;
    if node_type.is_empty() {
        return None;
    }
    let label = metadata_object_label(object).unwrap_or_else(|| node_type.clone());
    Some(Capture {
        capture_name: String::new(),
        node_type,
        text: label.clone(),
        label,
        line_start: None,
        line_end: None,
        byte_start: None,
        byte_end: None,
        fields: object.keys().cloned().collect(),
    })
}

pub(super) fn metadata_object_label(object: &Map<String, Value>) -> Option<String> {
    for key in ["name", "id", "arg", "attr", "module"] {
        if let Some(label) = object.get(key).and_then(metadata_value_label) {
            if !label.is_empty() {
                return Some(label);
            }
        }
    }
    if let Some(label) = object.get("value").and_then(metadata_value_label) {
        if !label.is_empty() {
            return Some(label);
        }
    }
    for key in [
        "name",
        "module",
        "path",
        "function",
        "type",
        "return_type",
        "declarator",
    ] {
        if let Some(label) = object.get(key).and_then(metadata_value_label) {
            if !label.is_empty() {
                return Some(label);
            }
        }
    }
    None
}

pub(super) fn metadata_value_label(value: &Value) -> Option<String> {
    match value {
        Value::String(text) => Some(text.clone()),
        Value::Number(number) => Some(number.to_string()),
        Value::Bool(boolean) => Some(boolean.to_string()),
        Value::Array(items) => Some(format!(
            "[{}]",
            items
                .iter()
                .filter_map(metadata_value_label)
                .map(|item| format!("'{item}'"))
                .collect::<Vec<_>>()
                .join(", ")
        )),
        Value::Object(object) => metadata_object_label(object),
        Value::Null => None,
    }
}

#[cfg(test)]
#[test]
fn captured_references_keep_specific_overrides() {
    assert_eq!(references::lookup("reference.call"), Some("CallExpression"));
    assert_eq!(references::lookup("reference.other"), Some("Reference"));
}

#[cfg(test)]
#[test]
fn python_traversal_skips_parameter_container() {
    assert!(python::skip("function_definition", "parameters"));
    assert!(!python::skip("call", "identifier"));
}
