use super::*;
impl Groups {
    pub(super) fn accept(
        &mut self,
        out: &mut Outputs<'_>,
        record: RawRecord,
    ) -> Result<(), NativeError> {
        match record {
            RawRecord::Node { table, id, row, .. } => self.add_node(out.nodes, table, id, row),
            RawRecord::Edge { table, id, row, .. } => {
                self.flush_node(out.nodes)?;
                self.add_edge(out, table, id, row)
            }
            RawRecord::NodeType { id, table, .. } => {
                self.flush_edge(out)?;
                self.add_type(out.types, id, table)
            }
        }
    }
}
