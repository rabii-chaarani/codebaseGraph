use super::*;
impl NativeBuilder {
    pub(super) fn assign_target(
        &mut self,
        target_label: &str,
        owner: &Owner,
        capture: &Capture,
        assignment_id: &str,
        syntax_id: &str,
    ) -> Result<GraphNodeRow, String> {
        let target_table = assignment_target_table(target_label, owner, &capture.node_type);
        let target = self.semantic_node(
            target_table,
            capture,
            target_label,
            &owner.node_id,
            &owner.qualified_name,
            None,
        );
        self.connect_owner(owner, &target)?;

        self.connect_target(&owner.node_id, assignment_id, &target.id, target_table)?;
        self.derived_from(&target.id, syntax_id)?;
        Ok(target)
    }
    fn connect_target(
        &mut self,
        owner_id: &str,
        assignment_id: &str,
        target_id: &str,
        target_table: &str,
    ) -> Result<(), String> {
        self.edge_if_allowed(
            "Defines",
            owner_id,
            target_id,
            &format!("defines_{}", target_table.to_lowercase()),
            empty_metadata(),
        )?;
        self.edge_if_allowed(
            "Assigns",
            assignment_id,
            target_id,
            "assignment_target",
            empty_metadata(),
        )?;
        Ok(())
    }
}
