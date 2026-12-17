use super::*;
impl StagingAccumulator {
    pub(super) fn edges(
        &mut self,
        partition: &GraphPartition,
        retained_edges: &BTreeSet<String>,
    ) -> Result<(), NativeError> {
        for edge in &partition.edges {
            if retained_edges.contains(&edge.id) {
                continue;
            }
            let source_order = partition::take_source_order(&mut self.next_source_order)?;
            self.push_raw(&RawRecord::Edge {
                table: edge.edge_type.clone(),
                id: edge.id.clone(),
                source_order,
                row: edge_fields(edge),
            })?;
        }
        Ok(())
    }
}
