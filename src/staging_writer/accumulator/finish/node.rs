use super::*;

impl Groups {
    pub(super) fn add_node(
        &mut self,
        nodes: &mut JsonTableSink,
        table: String,
        id: String,
        row: NodeStagedRow,
    ) -> Result<(), NativeError> {
        if let Some((current_table, current_id, current_row)) = self.node.as_mut() {
            if *current_table == table && *current_id == id {
                merge_node_value(current_row, row);
                return Ok(());
            }
        }

        self.flush_node(nodes)?;
        self.node = Some((table, id, row));
        Ok(())
    }
    pub(super) fn flush_node(&mut self, nodes: &mut JsonTableSink) -> Result<(), NativeError> {
        if let Some((table, _, row)) = self.node.take() {
            nodes.push(&table, &row)?;
        }
        Ok(())
    }
}
