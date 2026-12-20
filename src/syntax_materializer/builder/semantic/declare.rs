use super::*;
impl NativeBuilder {
    pub(in crate::syntax_materializer) fn emit_declaration(
        &mut self,
        table: &str,
        capture: &Capture,
        owner: &Owner,
        syntax_id: &str,
    ) -> Result<GraphNodeRow, String> {
        let semantic = self.owned_semantic_node(table, capture, owner)?;
        self.link_declaration(owner, &semantic.id, table)?;
        self.derived_from(&semantic.id, syntax_id)?;
        Ok(semantic)
    }

    fn link_declaration(&mut self, owner: &Owner, id: &str, table: &str) -> Result<(), String> {
        self.edge(
            "Defines",
            &owner.node_id,
            id,
            &format!("defines_{}", table.to_lowercase()),
            empty_metadata(),
        )?;
        if matches!(
            owner.table.as_str(),
            "Module" | "Scope" | "Class" | "Function" | "Method"
        ) {
            self.edge(
                "Declares",
                &owner.node_id,
                id,
                &format!("declares_{}", table.to_lowercase()),
                empty_metadata(),
            )?;
        }
        Ok(())
    }
}
