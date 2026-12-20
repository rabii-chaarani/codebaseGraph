use super::*;
impl NativeBuilder {
    pub(in crate::syntax_materializer) fn link_declaration(
        &mut self,
        owner: &Owner,
        id: &str,
        table: &str,
    ) -> Result<(), String> {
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
