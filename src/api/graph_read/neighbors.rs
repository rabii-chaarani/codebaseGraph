use super::*;
pub(super) fn query_relation_neighbors(
    conn: &Connection,
    schema: &serde_json::Value,
    node_id: &str,
    node_type: &str,
    relation: &str,
    direction: &str,
    limit: usize,
) -> Result<Vec<serde_json::Value>, String> {
    let neighbor_types = targets::types(schema, relation, direction, node_type);
    let mut neighbors = Vec::new();
    for neighbor_type in neighbor_types {
        if neighbors.len() >= limit {
            break;
        }
        let remaining = limit - neighbors.len();
        let edge = Edge {
            node_id,
            node_type,
            direction,
            relation,
        };
        neighbors.extend(edge.load(conn, neighbor_type, remaining)?);
    }
    Ok(neighbors)
}
struct Edge<'a> {
    node_id: &'a str,
    node_type: &'a str,
    direction: &'a str,
    relation: &'a str,
}
mod fetch;
