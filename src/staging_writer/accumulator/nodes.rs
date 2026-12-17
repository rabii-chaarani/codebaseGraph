use super::*;
impl StagingAccumulator {
    pub(super) fn nodes(
        &mut self,
        partition: &GraphPartition,
        retained_nodes: &BTreeSet<String>,
    ) -> Result<(), NativeError> {
        for node in &partition.nodes {
            let source_order = partition::take_source_order(&mut self.next_source_order)?;
            self.push_raw(&RawRecord::NodeType {
                id: node.id.clone(),
                table: node.table.clone(),
                source_order,
            })?;
            if retained_nodes.contains(&node.id) {
                continue;
            }
            let row = node_fields(
                node,
                (node.table == "File").then_some(partition.entry.content_hash.as_str()),
            );
            self.push_raw(&RawRecord::Node {
                table: node.table.clone(),
                id: node.id.clone(),
                source_order,
                row,
            })?;
        }
        Ok(())
    }
}
