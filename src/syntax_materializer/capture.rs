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
mod parameters;
pub(super) use parameters::{parameter_capture, parameter_child_ids};
mod parameter_name;
pub(super) use parameter_name::parameter_label;
mod annotation;
pub(super) use annotation::parameter_annotation_capture;
mod returns;
pub(super) use returns::{first_child_with_type, return_type_capture};
mod fortran;
pub(super) use fortran::fortran_literal_capture;
mod metadata;
pub(super) use metadata::parser_like_metadata_capture;
mod object;
pub(super) use object::metadata_object_label;
mod render;
pub(super) use render::metadata_value_label;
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

#[cfg(test)]
#[test]
fn metadata_label_prefers_name_over_type() {
    let data = serde_json::json!({"name":"x","type":"identifier"});
    assert_eq!(
        object::metadata_object_label(data.as_object().unwrap()).as_deref(),
        Some("x")
    );
}
