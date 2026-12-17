use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, BTreeSet};
use tree_sitter::Node;

mod collect;
pub(super) fn tree_sitter_fields(node: Node<'_>, source_bytes: &[u8]) -> BTreeMap<String, Value> {
    let mut fields = BTreeMap::new();
    let mut field_types = Map::new();
    let mut field_descendant_types = Map::new();

    collect::collect(
        node,
        source_bytes,
        &mut fields,
        &mut field_types,
        &mut field_descendant_types,
    );
    augment_field_metadata(
        node,
        source_bytes,
        &mut fields,
        &mut field_types,
        &mut field_descendant_types,
    );
    if !field_types.is_empty() {
        fields.insert("_field_types".to_string(), Value::Object(field_types));
    }
    if !field_descendant_types.is_empty() {
        fields.insert(
            "_field_descendant_types".to_string(),
            Value::Object(field_descendant_types),
        );
    }
    fields
}

mod calls;
mod labels;
mod literals;
mod metadata;
mod modules;
use metadata::augment_field_metadata;

mod direct;
mod names;
mod python;
mod syntax;
mod wat;
use direct::direct_named_child_text;
use names::derived_name;
use python::add_python_import_fields;
use syntax::syntax_label;
use wat::wat_import_parts;
pub(super) fn declarator_name(node: Option<Node<'_>>, source_bytes: &[u8]) -> String {
    let Some(node) = node else {
        return String::new();
    };
    for field_name in ["name", "declarator"] {
        let Some(child) = node.child_by_field_name(field_name) else {
            continue;
        };
        let label = if field_name == "declarator" {
            declarator_name(Some(child), source_bytes)
        } else {
            node_text(child, source_bytes)
                .map(|value| clean_label(&value))
                .unwrap_or_default()
        };
        if !label.is_empty() {
            return label;
        }
    }
    if matches!(
        node.kind(),
        "identifier"
            | "field_identifier"
            | "type_identifier"
            | "qualified_identifier"
            | "namespace_identifier"
    ) {
        return node_text(node, source_bytes)
            .map(|value| clean_label(&value))
            .unwrap_or_default();
    }
    for child in named_children(node) {
        let label = declarator_name(Some(child), source_bytes);
        if !label.is_empty() {
            return label;
        }
    }
    String::new()
}

pub(super) fn import_module(node: Node<'_>, source_bytes: &[u8]) -> String {
    match node.kind() {
        "preproc_include" => node
            .child_by_field_name("path")
            .and_then(|path| node_text(path, source_bytes))
            .map(|value| strip_import_delimiters(&value))
            .unwrap_or_default(),
        "use_declaration" => named_children(node)
            .into_iter()
            .next()
            .and_then(|child| node_text(child, source_bytes))
            .map(|value| clean_label(&value))
            .unwrap_or_default(),
        "import_declaration" => {
            for candidate_type in [
                "interpreted_string_literal_content",
                "raw_string_literal_content",
                "interpreted_string_literal",
                "raw_string_literal",
                "string_literal",
            ] {
                let label = first_descendant_text(node, source_bytes, &[candidate_type]);
                if !label.is_empty() {
                    return strip_import_delimiters(&label);
                }
            }
            String::new()
        }
        "use_statement" => first_descendant_text(node, source_bytes, &["module_name", "name"]),
        _ => String::new(),
    }
}

pub(super) fn named_children(node: Node<'_>) -> Vec<Node<'_>> {
    (0..node.named_child_count())
        .filter_map(|index| node.named_child(index))
        .collect()
}

pub(super) fn named_children_with_indices(node: Node<'_>) -> Vec<(usize, Node<'_>)> {
    (0..node.child_count())
        .filter_map(|index| {
            let child = node.child(index)?;
            child.is_named().then_some((index, child))
        })
        .collect()
}

pub(super) fn node_types(node: Node<'_>) -> BTreeSet<String> {
    let mut types = BTreeSet::new();
    collect_node_types(node, &mut types);
    types
}

pub(super) fn collect_node_types(node: Node<'_>, types: &mut BTreeSet<String>) {
    let kind = node.kind();
    if !kind.is_empty() {
        types.insert(kind.to_string());
    }
    for child in named_children(node) {
        collect_node_types(child, types);
    }
}

pub(super) fn first_descendant<'a>(node: Node<'a>, node_types: &[&str]) -> Option<Node<'a>> {
    for child in named_children(node) {
        if node_types
            .iter()
            .any(|node_type| child.kind() == *node_type)
        {
            return Some(child);
        }
        if let Some(found) = first_descendant(child, node_types) {
            return Some(found);
        }
    }
    None
}

pub(super) fn first_descendant_text(
    node: Node<'_>,
    source_bytes: &[u8],
    node_types: &[&str],
) -> String {
    first_descendant(node, node_types)
        .and_then(|descendant| node_text(descendant, source_bytes))
        .map(|value| clean_label(&value))
        .unwrap_or_default()
}

pub(super) fn node_text(node: Node<'_>, source_bytes: &[u8]) -> Option<String> {
    node.utf8_text(source_bytes)
        .ok()
        .map(str::to_string)
        .filter(|value| !value.is_empty())
}

pub(super) fn first_field_label(fields: &BTreeMap<String, Value>) -> String {
    for key in ["name", "id", "module", "path", "function"] {
        let Some(value) = fields.get(key).and_then(Value::as_str) else {
            continue;
        };
        if !value.is_empty() {
            return value.to_string();
        }
    }
    String::new()
}

pub(super) fn strip_import_delimiters(value: &str) -> String {
    value
        .trim()
        .trim_matches('"')
        .trim_matches('\'')
        .trim_matches('<')
        .trim_matches('>')
        .trim()
        .to_string()
}

pub(super) fn strip_literal_delimiters(value: &str) -> String {
    value
        .trim()
        .trim_matches('"')
        .trim_matches('\'')
        .to_string()
}

pub(super) fn parameter_annotation_from_text(
    node: Node<'_>,
    source_bytes: &[u8],
) -> Option<String> {
    let text = node_text(node, source_bytes)?;
    let annotation = text
        .split_once(':')?
        .1
        .split_once('=')
        .map(|(left, _)| left)
        .unwrap_or_else(|| text.split_once(':').map(|(_, right)| right).unwrap_or(""))
        .trim();
    if annotation.is_empty() {
        None
    } else {
        Some(annotation.to_string())
    }
}

pub(super) fn clean_label(value: &str) -> String {
    value.trim().replace('\n', " ")
}

#[cfg(test)]
#[test]
fn assignment_labels_retain_target_and_value() {
    let mut parser = tree_sitter::Parser::new();
    parser
        .set_language(&tree_sitter_python::LANGUAGE.into())
        .unwrap();
    let source = b"left = right";
    let tree = parser.parse(source, None).unwrap();
    let assignment = tree
        .root_node()
        .named_child(0)
        .unwrap()
        .named_child(0)
        .unwrap();
    let mut fields = BTreeMap::new();
    labels::apply(assignment, source, &mut fields);
    assert_eq!(fields["target"], "left");
    assert_eq!(fields["value"], "right");
}
#[cfg(test)]
#[test]
fn python_aliases_skip_blanks_and_keep_original_names() {
    assert_eq!(
        python::aliases(" a as b, , c "),
        vec![
            json!({"type":"alias","name":"a"}),
            json!({"type":"alias","name":"c"})
        ]
    );
}
