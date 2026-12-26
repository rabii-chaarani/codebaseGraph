use super::super::semantic::SemanticLink;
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
                self.emit_semantic(SemanticLink::Declaration, table, capture, owner, syntax_id)
            }
            "Assignment" => self.emit_tree_assignment(nodes, node, owner, syntax_id),
            "CallExpression" => self.emit_call(capture, owner, syntax_id),
            "Reference" => self.emit_reference(capture, owner, syntax_id),
            "Literal" if self.language == "fortran" => {
                let literal = fortran_literal_capture(nodes, node);
                let capture = literal.as_ref().unwrap_or(capture);
                self.emit_semantic(SemanticLink::Attachment, table, capture, owner, syntax_id)
            }
            _ => self.emit_semantic(SemanticLink::Attachment, table, capture, owner, syntax_id),
        }
    }
}
