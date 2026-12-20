mod annotation;
use annotation::parameter_annotation_from_text;
mod types;
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, BTreeSet};
use tree_sitter::Node;
use types::node_types;

mod collect;
pub(super) fn tree_sitter_fields(node: Node<'_>, source_bytes: &[u8]) -> BTreeMap<String, Value> {
    let mut fields = BTreeMap::new();
    let mut types = FieldTypes::default();
    collect::collect(node, source_bytes, &mut fields, &mut types);
    augment_field_metadata(node, source_bytes, &mut fields, &mut types);
    let FieldTypes {
        field_types,
        field_descendant_types,
    } = types;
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

mod children;
mod declarator;
mod imports;
mod text;
pub(super) use children::named_children_with_indices;
use children::{first_descendant, first_descendant_text, named_children};
use declarator::declarator_name;
use imports::import_module;
use text::{clean_label, strip_import_delimiters, strip_literal_delimiters};
pub(super) use text::{first_field_label, node_text};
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
#[cfg(test)]
#[test]
fn fallback_labels_skip_empty_and_non_string_fields() {
    let fields = BTreeMap::from([
        ("name".into(), json!("")),
        ("id".into(), json!(123)),
        ("module".into(), json!("example")),
        ("path".into(), json!("other")),
    ]);
    assert_eq!(text::first_field_label(&fields), "example");
}

#[derive(Default)]
struct FieldTypes {
    field_types: Map<String, Value>,
    field_descendant_types: Map<String, Value>,
}
impl FieldTypes {
    fn record(&mut self, name: &str, child: Node<'_>) {
        self.field_types
            .insert(name.to_string(), json!(child.kind()));
        self.field_descendant_types.insert(
            name.to_string(),
            json!(node_types(child).into_iter().collect::<Vec<_>>()),
        );
    }
}
