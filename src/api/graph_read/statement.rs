use super::*;
pub(super) fn neighbor_statement(
    node_type: &str,
    neighbor_type: &str,
    relation: &str,
    direction: &str,
    node_id: &str,
    limit: usize,
) -> String {
    let ordering = if relation == "SyntaxChild" {
        " ORDER BY edge.child_index, neighbor.id"
    } else {
        ""
    };
    let node = cypher_identifier(node_type);
    let neighbor = cypher_identifier(neighbor_type);
    let edge = cypher_identifier(relation);
    let id = cypher_single_quoted(node_id);
    let pattern = if direction == "outgoing" {
        format!("(source:`{node}` {{id: '{id}'}})-[:`FROM_{edge}`]->(edge:`{edge}`)-[:`TO_{edge}`]->(neighbor:`{neighbor}`)")
    } else {
        format!("(neighbor:`{neighbor}`)-[:`FROM_{edge}`]->(edge:`{edge}`)-[:`TO_{edge}`]->(target:`{node}` {{id: '{id}'}})")
    };
    format!("MATCH {pattern} RETURN neighbor.id, neighbor.label, neighbor.qualified_name, neighbor.path, neighbor.line_start, neighbor.line_end, neighbor.summary, edge.id, edge.kind, edge.source_id, edge.target_id, edge.confidence, edge.metadata, edge.field_name, edge.child_index{ordering} LIMIT {limit}")
}
