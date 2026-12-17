mod annotations;
mod assignment;
mod calls;
mod declare;
mod dependency;
mod imports;
mod metadata;
mod parameters;
mod returns;
mod target;
mod value;
use super::{NativeBuilder, Owner};
use crate::syntax_materializer::{
    assignment_target_label, assignment_target_table, call_value_child, empty_metadata,
    import_label, json_field_label, parameter_annotation_capture, parameter_capture,
    parameter_child_ids, parser_like_metadata_capture, return_type_capture, symbol_key,
    table_for_node_type, tree_capture, Capture, GraphNodeRow, NativeSyntaxArena, TreeNodeRef,
};
use serde_json::Value;

impl NativeBuilder {
    pub(in crate::syntax_materializer) fn emit_reference(
        &mut self,
        capture: &Capture,
        owner: &Owner,
        syntax_id: &str,
    ) -> Result<GraphNodeRow, String> {
        let reference = self.semantic_node(
            "Reference",
            capture,
            &capture.label,
            &owner.node_id,
            &owner.qualified_name,
            None,
        );
        self.connect_owner(owner, &reference)?;
        self.emit_reference_edges(&reference, &reference.label, "reference")?;
        self.derived_from(&reference.id, syntax_id)?;
        Ok(reference)
    }

    pub(in crate::syntax_materializer) fn emit_simple_semantic(
        &mut self,
        table: &str,
        capture: &Capture,
        owner: &Owner,
        syntax_id: &str,
    ) -> Result<GraphNodeRow, String> {
        let semantic = self.semantic_node(
            table,
            capture,
            &capture.label,
            &owner.node_id,
            &owner.qualified_name,
            None,
        );
        self.connect_owner(owner, &semantic)?;
        if table == "Parameter" {
            self.edge_if_allowed(
                "HasParameter",
                &owner.node_id,
                &semantic.id,
                "captured_parameter",
                empty_metadata(),
            )?;
        }
        if table == "ReturnType" {
            self.edge_if_allowed(
                "HasReturnType",
                &owner.node_id,
                &semantic.id,
                "captured_return_type",
                empty_metadata(),
            )?;
            let type_node = self.emit_type_annotation_label(
                &semantic.label,
                capture,
                &semantic.id,
                &semantic.qualified_name,
            )?;
            self.edge_if_allowed(
                "HasTypeAnnotation",
                &semantic.id,
                &type_node.id,
                "return_type_annotation",
                empty_metadata(),
            )?;
        }
        if table == "TypeAnnotation" {
            self.edge_if_allowed(
                "HasTypeAnnotation",
                &owner.node_id,
                &semantic.id,
                "captured_type_annotation",
                empty_metadata(),
            )?;
            self.emit_reference_edges(&semantic, &semantic.label, "type_annotation")?;
        }
        if matches!(table, "DocumentationSource" | "DocumentationChunk") {
            self.edge_if_allowed(
                "Documents",
                &semantic.id,
                &owner.node_id,
                "documents_owner",
                empty_metadata(),
            )?;
            self.edge_if_allowed(
                "EvidencedBy",
                &semantic.id,
                syntax_id,
                "parser_evidence",
                empty_metadata(),
            )?;
        }
        self.derived_from(&semantic.id, syntax_id)?;
        Ok(semantic)
    }

    pub(in crate::syntax_materializer) fn emit_reference_edges(
        &mut self,
        source: &GraphNodeRow,
        label: &str,
        kind_prefix: &str,
    ) -> Result<Option<GraphNodeRow>, String> {
        let Some(target) = self.resolve_reference_target(label) else {
            return Ok(None);
        };
        if target.id == source.id {
            return Ok(None);
        }
        let mut metadata = empty_metadata();
        metadata.insert("label".to_string(), Value::String(label.to_string()));
        metadata.insert("resolver".to_string(), Value::String("label".to_string()));
        self.edge_if_allowed(
            "References",
            &source.id,
            &target.id,
            &format!("{}_reference", kind_prefix),
            metadata.clone(),
        )?;
        self.edge_if_allowed(
            "ResolvesTo",
            &source.id,
            &target.id,
            &format!("{}_resolution", kind_prefix),
            metadata,
        )?;
        Ok(Some(target))
    }

    pub(in crate::syntax_materializer) fn resolve_reference_target(
        &mut self,
        label: &str,
    ) -> Option<GraphNodeRow> {
        let reference_label = label.trim();
        if reference_label.is_empty() {
            return None;
        }
        let short = reference_label
            .rsplit('.')
            .next()
            .unwrap_or(reference_label);
        for candidate in [reference_label, short] {
            let key = symbol_key(candidate);
            if let Some(ids) = self.symbols_by_name.get(&key) {
                for node_id in ids.iter().rev() {
                    if let Some(node) = self.nodes.get(node_id) {
                        return Some(node.clone());
                    }
                }
            }
        }
        Some(self.symbol_node(reference_label))
    }
}

#[cfg(test)]
#[test]
fn assignment_labels_are_language_specific() {
    assert_eq!(assignment::label("python", "x"), "Assignment");
    assert_eq!(assignment::label("rust", "x"), "x");
}

#[cfg(test)]
#[test]
fn unnamed_parameters_use_position() {
    let mut label = String::new();
    parameters::ensure_label(&mut label, 2);
    assert_eq!(label, "param_2");
}

#[cfg(test)]
#[test]
fn unknown_import_owners_use_scope() {
    let owner = Owner {
        node_id: "node".into(),
        scope_id: "scope".into(),
        table: "Expression".into(),
        qualified_name: String::new(),
    };
    assert_eq!(imports::source(&owner), "scope");
}
