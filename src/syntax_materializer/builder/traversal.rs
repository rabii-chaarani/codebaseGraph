mod file;
mod module;
use super::{NativeBuilder, Owner};
use crate::syntax_materializer::GraphNodeRow;
use crate::syntax_materializer::{
    empty_metadata, fortran_literal_capture, module_label, semantic_child_ids,
    should_derive_root_module, table_for_capture, table_for_node_type, tree_capture,
    NativeSyntaxArena, TreeNodeRef,
};

impl NativeBuilder {
    pub(in crate::syntax_materializer) fn build_tree(
        &mut self,
        nodes: &NativeSyntaxArena<'_>,
        root_id: usize,
    ) -> Result<(), String> {
        let Some(root) = nodes.get_node(root_id) else {
            return Err("tree graph root node is missing".to_string());
        };
        let file = self.file_root()?;
        self.materialize_syntax_tree(nodes, root_id, &file.id)?;

        if matches!(
            root.node_type(),
            "Module" | "module" | "program" | "source_file"
        ) {
            let owner = self.module_owner(root, &file)?;
            for child_id in root.children {
                self.traverse_tree_node(nodes, *child_id, &owner)?;
            }
        } else {
            let owner = self.file_owner(&file)?;
            self.traverse_tree_node(nodes, root_id, &owner)?;
        }
        Ok(())
    }

    fn materialize_syntax_tree(
        &mut self,
        nodes: &NativeSyntaxArena<'_>,
        root_id: usize,
        file_id: &str,
    ) -> Result<(), String> {
        let Some(root) = nodes.get_node(root_id) else {
            return Err("tree graph root node is missing".to_string());
        };
        let root_capture = tree_capture(root);
        let root_syntax_id = self.syntax_capture(&root_capture);
        self.edge(
            "EvidencedBy",
            file_id,
            &root_syntax_id,
            "syntax_root",
            empty_metadata(),
        )?;
        self.materialize_syntax_children(nodes, root, &root_syntax_id)
    }

    fn materialize_syntax_children(
        &mut self,
        nodes: &NativeSyntaxArena<'_>,
        parent: TreeNodeRef<'_>,
        parent_syntax_id: &str,
    ) -> Result<(), String> {
        for (child_index, child_id) in parent.children.iter().enumerate() {
            let Some(child) = nodes.get_node(*child_id) else {
                return Err(format!("tree graph node {child_id} is missing"));
            };
            let child_capture = tree_capture(child);
            let child_syntax_id = self.syntax_capture(&child_capture);
            self.syntax_child(
                parent_syntax_id,
                &child_syntax_id,
                child.field_name(),
                child_index,
            )?;
            self.materialize_syntax_children(nodes, child, &child_syntax_id)?;
        }
        Ok(())
    }

    pub(in crate::syntax_materializer) fn traverse_tree_node(
        &mut self,
        nodes: &NativeSyntaxArena<'_>,
        node_id: usize,
        owner: &Owner,
    ) -> Result<(), String> {
        let Some(node) = nodes.get_node(node_id) else {
            return Err(format!("tree graph node {node_id} is missing"));
        };
        let next_owner = self.emit_tree_node(nodes, node, owner)?;
        let child_owner = next_owner.as_ref().unwrap_or(owner);
        for child_id in semantic_child_ids(nodes, node, &self.language) {
            self.traverse_tree_node(nodes, child_id, child_owner)?;
        }
        self.emit_parser_like_metadata_fields(node, child_owner)?;
        Ok(())
    }

    pub(in crate::syntax_materializer) fn emit_tree_node(
        &mut self,
        nodes: &NativeSyntaxArena<'_>,
        node: TreeNodeRef<'_>,
        owner: &Owner,
    ) -> Result<Option<Owner>, String> {
        let mut capture = tree_capture(node);
        if self.language == "python" {
            capture.capture_name.clear();
        }
        let syntax_id = self.syntax_capture(&capture);
        let capture_table = table_for_capture(&capture.capture_name, owner);
        let from_capture = capture_table.is_some();
        let Some(table) = capture_table.or_else(|| table_for_node_type(&capture.node_type, owner))
        else {
            return Ok(None);
        };
        let semantic = match table.as_str() {
            "ImportDeclaration" => self.emit_tree_import(node, owner, &syntax_id)?,
            "Class" | "Function" | "Method" => {
                self.emit_declaration(&table, &capture, owner, &syntax_id)?
            }
            "Assignment" => self.emit_tree_assignment(nodes, node, owner, &syntax_id)?,
            "CallExpression" => self.emit_call(&capture, owner, &syntax_id)?,
            "Reference" => self.emit_reference(&capture, owner, &syntax_id)?,
            "Literal" => {
                let literal_capture = if self.language == "fortran" {
                    fortran_literal_capture(nodes, node).unwrap_or_else(|| capture.clone())
                } else {
                    capture.clone()
                };
                self.emit_simple_semantic("Literal", &literal_capture, owner, &syntax_id)?
            }
            _ => self.emit_simple_semantic(&table, &capture, owner, &syntax_id)?,
        };
        if matches!(
            table.as_str(),
            "Class" | "Function" | "Method" | "Component"
        ) {
            let scope = self.scope_for(&semantic);
            self.edge(
                "Contains",
                &semantic.id,
                &scope.id,
                &format!("{}_contains_scope", table.to_lowercase()),
                empty_metadata(),
            )?;
            self.edge(
                "HasScope",
                &semantic.id,
                &scope.id,
                &format!("{}_scope", table.to_lowercase()),
                empty_metadata(),
            )?;
            if matches!(table.as_str(), "Function" | "Method")
                && (self.language == "python" || !from_capture)
            {
                self.emit_tree_parameters(nodes, node, &semantic)?;
                self.emit_tree_return_type(nodes, node, &semantic)?;
            }
            return Ok(Some(Owner {
                node_id: semantic.id.clone(),
                table,
                qualified_name: semantic.qualified_name.clone(),
                scope_id: scope.id.clone(),
            }));
        }
        Ok(None)
    }
}

#[cfg(test)]
#[test]
fn file_label_uses_last_component() {
    assert_eq!(file::label("folder/sub/a.rs"), "a.rs");
}
