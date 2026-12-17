use super::*;
impl NativeBuilder {
    pub(super) fn annotate_target(
        &mut self,
        node: TreeNodeRef<'_>,
        capture: &Capture,
        target: &GraphNodeRow,
    ) -> Result<(), String> {
        if let Some(annotation) = json_field_label(node, "annotation") {
            let type_node = self.emit_type_annotation_label(
                &annotation,
                capture,
                &target.id,
                &target.qualified_name,
            )?;
            self.edge_if_allowed(
                "HasTypeAnnotation",
                &target.id,
                &type_node.id,
                "assignment_annotation",
                empty_metadata(),
            )?;
        }
        Ok(())
    }
    pub(super) fn assign_value(
        &mut self,
        nodes: &NativeSyntaxArena<'_>,
        node: TreeNodeRef<'_>,
        owner: &Owner,
        assignment_id: &str,
    ) -> Result<(), String> {
        if let Some(value_id) = call_value_child(nodes, node) {
            let Some(value_node) = nodes.get_node(value_id) else {
                return Ok(());
            };
            let call_capture = tree_capture(value_node);
            let call_syntax_id = self.syntax_capture(&call_capture);
            let call = self.emit_call(&call_capture, owner, &call_syntax_id)?;
            self.edge_if_allowed(
                "Assigns",
                assignment_id,
                &call.id,
                "assignment_value",
                empty_metadata(),
            )?;
        }
        Ok(())
    }
}
