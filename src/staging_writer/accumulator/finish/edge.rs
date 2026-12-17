use super::*;

impl Groups {
    pub(super) fn add_edge(
        &mut self,
        out: &mut Outputs<'_>,
        table: String,
        id: String,
        row: EdgeStagedRow,
    ) -> Result<(), NativeError> {
        if let Some((current_table, current_id, current_row)) = self.edge.as_mut() {
            if *current_table == table && *current_id == id {
                merge_edge_value(current_row, row);
                return Ok(());
            }
        }

        self.flush_edge(out)?;
        self.edge = Some((table, id, row));
        Ok(())
    }
    pub(super) fn flush_edge(&mut self, out: &mut Outputs<'_>) -> Result<(), NativeError> {
        if let Some((table, id, row)) = self.edge.take() {
            connections::write_merged_edge(out.edges, out.endpoints, table, id, row)?;
        }
        Ok(())
    }
}
