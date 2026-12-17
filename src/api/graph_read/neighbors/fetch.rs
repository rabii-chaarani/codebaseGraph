use super::*;
impl Edge<'_> {
    pub(super) fn load(
        &self,
        conn: &Connection,
        neighbor_type: &str,
        remaining: usize,
    ) -> Result<Vec<serde_json::Value>, String> {
        let Self {
            node_type,
            direction,
            relation,
            ..
        } = *self;
        let statement = self.statement(neighbor_type, remaining);
        let mut result = match conn.query(&statement) {
            Ok(result) => result,
            Err(error) if is_missing_search_target_error(&error.to_string()) => {
                return Ok(Vec::new())
            }
            Err(error) => {
                return Err(format!(
                    "failed to query {direction} {relation} neighbors for {node_type}: {error}"
                ));
            }
        };
        Ok(result
            .by_ref()
            .take(remaining)
            .map(|row| neighbor::payload(&row, direction, relation, neighbor_type))
            .collect())
    }
    fn statement(&self, neighbor_type: &str, remaining: usize) -> String {
        neighbor_statement(
            self.node_type,
            neighbor_type,
            self.relation,
            self.direction,
            self.node_id,
            remaining,
        )
    }
}
