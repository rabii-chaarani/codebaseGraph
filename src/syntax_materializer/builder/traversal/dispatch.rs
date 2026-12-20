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
            "Literal" => {
                let literal_capture = if self.language == "fortran" {
                    fortran_literal_capture(nodes, node).unwrap_or_else(|| capture.clone())
                } else {
                    capture.clone()
                };
                self.emit_semantic(
                    SemanticLink::Attachment,
                    "Literal",
                    &literal_capture,
                    owner,
                    syntax_id,
                )
            }
            _ => self.emit_semantic(SemanticLink::Attachment, table, capture, owner, syntax_id),
        }
    }
}
