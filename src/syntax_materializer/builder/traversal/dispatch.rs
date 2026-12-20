use super::*;
impl NativeBuilder {
    pub(super) fn dispatch(
        &mut self,
        nodes: &NativeSyntaxArena<'_>,
        node: TreeNodeRef<'_>,
        owner: &Owner,
        table: &str,
        capture: &Capture,
        syntax_id: &str,
    ) -> Result<GraphNodeRow, String> {
        match table {
            "ImportDeclaration" => self.emit_tree_import(node, owner, syntax_id),
            "Class" | "Function" | "Method" => {
                let semantic = self.owned_semantic_node(table, capture, owner)?;
                self.link_declaration(owner, &semantic.id, table)?;
                self.derived_from(&semantic.id, syntax_id)?;
                Ok(semantic)
            }
            "Assignment" => self.emit_tree_assignment(nodes, node, owner, syntax_id),
            "CallExpression" => self.emit_call(capture, owner, syntax_id),
            "Reference" => self.emit_reference(capture, owner, syntax_id),
            "Literal" => self.emit_literal(nodes, node, capture, owner, syntax_id),
            _ => self.emit_simple_semantic(table, capture, owner, syntax_id),
        }
    }

    fn emit_literal(
        &mut self,
        nodes: &NativeSyntaxArena<'_>,
        node: TreeNodeRef<'_>,
        capture: &Capture,
        owner: &Owner,
        syntax_id: &str,
    ) -> Result<GraphNodeRow, String> {
        let literal_capture = if self.language == "fortran" {
            fortran_literal_capture(nodes, node).unwrap_or_else(|| capture.clone())
        } else {
            capture.clone()
        };
        self.emit_simple_semantic("Literal", &literal_capture, owner, syntax_id)
    }
}
