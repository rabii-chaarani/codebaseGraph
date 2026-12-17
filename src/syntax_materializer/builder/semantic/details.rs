use super::*;
impl NativeBuilder {
    pub(super) fn captured_return(
        &mut self,
        owner: &Owner,
        semantic: &GraphNodeRow,
        capture: &Capture,
    ) -> Result<(), String> {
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
        Ok(())
    }
    pub(super) fn document(
        &mut self,
        owner: &Owner,
        semantic: &GraphNodeRow,
        syntax_id: &str,
    ) -> Result<(), String> {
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
        Ok(())
    }
}
