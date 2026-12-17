mod ownership;
mod row;
mod validate;
use super::{NativeBuilder, Owner};
use crate::syntax_materializer::{empty_metadata, graph_id, GraphEdgeRow, GraphNodeRow};
use serde_json::{Map, Value};

impl NativeBuilder {
    pub(in crate::syntax_materializer) fn edge_if_allowed(
        &mut self,
        edge_type: &str,
        source_id: &str,
        target_id: &str,
        kind: &str,
        metadata: Map<String, Value>,
    ) -> Result<(), String> {
        let Some(source) = self.nodes.get(source_id) else {
            return Ok(());
        };
        let Some(target) = self.nodes.get(target_id) else {
            return Ok(());
        };
        if self
            .relation_allowlist
            .allows(edge_type, &source.table, &target.table)
        {
            self.edge(edge_type, source_id, target_id, kind, metadata)?;
        }
        Ok(())
    }

    pub(in crate::syntax_materializer) fn edge(
        &mut self,
        edge_type: &str,
        source_id: &str,
        target_id: &str,
        kind: &str,
        metadata: Map<String, Value>,
    ) -> Result<GraphEdgeRow, String> {
        self.validate(edge_type, source_id, target_id)?;
        let edge = row::build(edge_type, source_id, target_id, kind, metadata);
        self.edges
            .entry(edge.id.clone())
            .or_insert_with(|| edge.clone());
        Ok(self.edges.get(&edge.id).cloned().unwrap_or(edge))
    }
}
#[cfg(test)]
#[test]
fn edge_key_includes_kind() {
    let edge = row::build("Calls", "a", "b", "direct", empty_metadata());
    assert_eq!(edge.metadata["canonical_key"], "Calls|a|b|direct");
}
