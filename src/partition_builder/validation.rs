use super::*;
impl GraphPartition {
    pub(crate) fn validate_raw_rows(&self) -> Result<(), String> {
        if self.entry.partition_id != hash::partition_id(&self.entry.path) {
            return Err(format!(
                "partition {} does not match path {}",
                self.entry.partition_id, self.entry.path
            ));
        }

        let (expected_node_ids, expected_node_types) = node_index(&self.nodes);
        let (expected_edge_ids, expected_edge_types) = edge_index(&self.edges);
        if self.entry.node_ids != expected_node_ids {
            return Err("entry node_ids do not match raw node rows".to_string());
        }
        if self.entry.edge_ids != expected_edge_ids {
            return Err("entry edge_ids do not match raw edge rows".to_string());
        }
        if self.entry.node_types != expected_node_types {
            return Err("entry node_types do not match raw node rows".to_string());
        }
        if self.entry.edge_types != expected_edge_types {
            return Err("entry edge_types do not match raw edge rows".to_string());
        }
        self.validate_counts()
    }
    fn validate_counts(&self) -> Result<(), String> {
        if self.entry.node_count != self.nodes.len() {
            return Err("entry node_count does not match raw node rows".to_string());
        }
        if self.entry.edge_count != self.edges.len() {
            return Err("entry edge_count does not match raw edge rows".to_string());
        }

        Ok(())
    }
}
