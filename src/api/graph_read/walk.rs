use super::*;
impl Traversal {
    pub(super) fn run(
        &mut self,
        conn: &Connection,
        schema: &serde_json::Value,
        relations: &[String],
        limit: usize,
        depth_limit: usize,
    ) -> Result<(), String> {
        while let Some((id, kind, depth)) = self.frontier.pop_front() {
            for relation in relations {
                for direction in ["outgoing", "incoming"] {
                    let remaining = limit.saturating_sub(self.context.len());
                    if remaining == 0 {
                        return Ok(());
                    }
                    let neighbors = query_relation_neighbors(
                        conn, schema, &id, &kind, relation, direction, remaining,
                    )?;
                    for neighbor in neighbors {
                        self.accept(neighbor, direction, relation, depth + 1, depth_limit);
                        if self.context.len() >= limit {
                            return Ok(());
                        }
                    }
                }
            }
        }
        Ok(())
    }
}
