use super::*;
impl Candidates {
    pub(super) fn query(
        &mut self,
        conn: &Connection,
        index: &serde_json::Value,
        index_layer: &str,
        query: &str,
        limit: usize,
    ) -> Result<(), String> {
        let index_name = value_str(index, "name");
        for node_type in node_types(index) {
            let name = format!("{index_name}_{node_type}");
            let hits = search_fts_index(
                conn,
                node_type,
                &name,
                query,
                limit,
                self.order,
                index_layer,
            )?;
            if index_layer == "syntax" {
                self.syntax.extend(hits);
            } else {
                self.semantic.extend(hits);
            }
            self.order += 1;
        }
        Ok(())
    }
}
