use super::*;
impl NativeBuilder {
    pub(in crate::syntax_materializer) fn emit_simple_semantic(
        &mut self,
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

        self.attach(table, owner, &semantic, capture, syntax_id)?;
        self.derived_from(&semantic.id, syntax_id)?;
        Ok(semantic)
    }
}
