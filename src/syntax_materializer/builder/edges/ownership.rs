use super::*;
impl NativeBuilder {
    pub(in crate::syntax_materializer) fn connect_owner(
        &mut self,
        owner: &Owner,
        semantic: &GraphNodeRow,
    ) -> Result<(), String> {
        self.edge(
            "Contains",
            &owner.node_id,
            &semantic.id,
            &format!("contains_{}", semantic.table.to_lowercase()),
            empty_metadata(),
        )?;
        if !owner.scope_id.is_empty() {
            self.edge(
                "Contains",
                &owner.scope_id,
                &semantic.id,
                &format!("scope_contains_{}", semantic.table.to_lowercase()),
                empty_metadata(),
            )?;
        }
        Ok(())
    }

    pub(in crate::syntax_materializer) fn derived_from(
        &mut self,
        semantic_id: &str,
        syntax_id: &str,
    ) -> Result<(), String> {
        if self.nodes.contains_key(syntax_id) {
            self.edge(
                "DerivedFrom",
                semantic_id,
                syntax_id,
                "parser_capture",
                empty_metadata(),
            )?;
        }
        Ok(())
    }

    pub(in crate::syntax_materializer) fn syntax_child(
        &mut self,
        parent_id: &str,
        child_id: &str,
        field_name: Option<&str>,
        child_index: usize,
    ) -> Result<(), String> {
        let edge = self.edge(
            "SyntaxChild",
            parent_id,
            child_id,
            "syntax_child",
            empty_metadata(),
        )?;
        if let Some(stored) = self.edges.get_mut(&edge.id) {
            stored.field_name = field_name.map(str::to_string);
            stored.child_index = Some(child_index as i64);
        }
        Ok(())
    }
}
