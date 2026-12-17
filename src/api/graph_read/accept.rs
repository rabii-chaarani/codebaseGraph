use super::*;
impl Traversal {
    pub(super) fn accept(
        &mut self,
        neighbor: serde_json::Value,
        direction: &str,
        relation: &str,
        depth: usize,
        depth_limit: usize,
    ) {
        let neighbor_id = value_str(&neighbor, "id").to_string();
        let neighbor_type = value_str(&neighbor, "type").to_string();
        if neighbor_id.is_empty() || neighbor_type.is_empty() {
            return;
        }
        let dedupe_key = format!("{direction}:{relation}:{neighbor_type}:{neighbor_id}");
        if !self.seen.insert(dedupe_key) {
            return;
        }
        if depth < depth_limit {
            self.frontier.push_back((neighbor_id, neighbor_type, depth));
        }
        self.context.push(neighbor);
    }
}
