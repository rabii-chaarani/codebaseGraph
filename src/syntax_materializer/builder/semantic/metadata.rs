use super::*;
impl NativeBuilder {
    pub(in crate::syntax_materializer) fn emit_parser_like_metadata_fields(
        &mut self,
        node: TreeNodeRef<'_>,
        owner: &Owner,
    ) -> Result<(), String> {
        if self.language == "python" {
            return Ok(());
        }
        for field_name in ["_field_types", "_field_descendant_types"] {
            let Some(capture) = parser_like_metadata_capture(node, field_name) else {
                continue;
            };
            let syntax_id = self.syntax_capture(&capture);
            if let Some(table) = table_for_node_type(&capture.node_type, owner) {
                self.emit_semantic(
                    SemanticLink::Attachment,
                    &table,
                    &capture,
                    owner,
                    &syntax_id,
                )?;
            }
        }
        Ok(())
    }
}
