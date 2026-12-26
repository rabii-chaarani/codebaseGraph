use super::*;
impl NativeBuilder {
    pub(super) fn validate(
        &self,
        edge_type: &str,
        source_id: &str,
        target_id: &str,
    ) -> Result<(), String> {
        let source_table = self.nodes.get(source_id).map(|node| node.table.clone());
        let target_table = self.nodes.get(target_id).map(|node| node.table.clone());
        if let (Some(source_table), Some(target_table)) = (&source_table, &target_table) {
            if !self
                .relation_allowlist
                .allows(edge_type, source_table, target_table)
            {
                return Err(format!(
                    "relation {edge_type} does not allow {source_table} -> {target_table}"
                ));
            }
        }
        Ok(())
    }
}
