use super::*;
impl NativeBuilder {
    pub(in crate::syntax_materializer) fn emit_tree_assignment(
        &mut self,
        nodes: &NativeSyntaxArena<'_>,
        node: TreeNodeRef<'_>,
        owner: &Owner,
        syntax_id: &str,
    ) -> Result<GraphNodeRow, String> {
        let capture = tree_capture(node);

        let assignment = self.assignment_row(owner, &capture);
        self.connect_owner(owner, &assignment)?;
        self.derived_from(&assignment.id, syntax_id)?;
        if let Some(label) = assignment_target_label(nodes, node) {
            let target = self.assign_target(&label, owner, &capture, &assignment.id, syntax_id)?;
            self.annotate_target(node, &capture, &target)?;
        }
        self.assign_value(nodes, node, owner, &assignment.id)?;
        Ok(assignment)
    }
    fn assignment_row(&mut self, owner: &Owner, capture: &Capture) -> GraphNodeRow {
        let label = label(&self.language, &capture.label);
        self.semantic_node(
            "Assignment",
            capture,
            label,
            &owner.node_id,
            &owner.qualified_name,
            None,
        )
    }
}
pub(super) fn label<'a>(language: &str, original: &'a str) -> &'a str {
    if language == "python" {
        "Assignment"
    } else {
        original
    }
}
