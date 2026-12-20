use super::*;
impl NativeBuilder {
    pub(in crate::syntax_materializer::builder) fn emit_semantic(
        &mut self,
        link: SemanticLink,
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

        match link {
            SemanticLink::Declaration => self.link_declaration(owner, &semantic.id, table)?,
            SemanticLink::Attachment => self.attach(table, owner, &semantic, capture, syntax_id)?,
        }
        self.derived_from(&semantic.id, syntax_id)?;
        Ok(semantic)
    }
}
