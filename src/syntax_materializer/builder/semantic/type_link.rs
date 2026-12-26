use super::*;
impl NativeBuilder {
    pub(super) fn attach_annotation(
        &mut self,
        owner: &Owner,
        semantic: &GraphNodeRow,
    ) -> Result<(), String> {
        self.edge_if_allowed(
            "HasTypeAnnotation",
            &owner.node_id,
            &semantic.id,
            "captured_type_annotation",
            empty_metadata(),
        )?;
        self.emit_reference_edges(semantic, &semantic.label, "type_annotation")?;
        Ok(())
    }
}
