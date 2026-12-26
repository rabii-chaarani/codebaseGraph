use crate::error::NativeError;
use crate::hash;
use crate::parser::ParseOutput;
use crate::profiles::ProfileSet;
use crate::protocol::{ManifestEntry, NativeSyntaxMaterializationRequest, SourceSnapshot};
use crate::syntax_materializer::{self, GraphEdgeRow, GraphNodeRow};
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, serde::Deserialize, serde::Serialize)]
pub(crate) struct GraphPartition {
    pub(crate) entry: ManifestEntry,
    pub(crate) nodes: Vec<GraphNodeRow>,
    pub(crate) edges: Vec<GraphEdgeRow>,
}

impl GraphPartition {
    pub(crate) fn set_artifact_key(&mut self, artifact_key: impl Into<String>) {
        self.entry.artifact_key = Some(artifact_key.into());
    }
}
mod validation;
pub(crate) fn build_partition(
    request: &NativeSyntaxMaterializationRequest,
    snapshot: &SourceSnapshot,
    parse: ParseOutput,
) -> Result<GraphPartition, NativeError> {
    let rows = syntax_materializer::build_syntax_tree_graph_rows(
        graph_meta(request, snapshot),
        &parse.root,
    )
    .map_err(NativeError::InvalidInput)?;
    let entry = manifest_entry(snapshot, &rows.nodes, &rows.edges);
    Ok(GraphPartition {
        entry,
        nodes: rows.nodes,
        edges: rows.edges,
    })
}

fn graph_meta(
    request: &NativeSyntaxMaterializationRequest,
    snapshot: &SourceSnapshot,
) -> BTreeMap<String, String> {
    let mut meta = BTreeMap::new();
    meta.insert("path".to_string(), snapshot.path.clone());
    meta.insert(
        "language".to_string(),
        snapshot.language.clone().unwrap_or_default(),
    );
    if let Some(grammar_version) = snapshot.language.as_deref().and_then(|language| {
        ProfileSet::new(&request.profiles)
            .profile_for_language(language)
            .map(|profile| profile.grammar_version.clone())
    }) {
        meta.insert("grammar_version".to_string(), grammar_version);
    }
    meta.insert("source_root".to_string(), request.source_root.clone());
    meta.insert(
        "repository_label".to_string(),
        request.repository_label.clone(),
    );
    if !request.ontology_schema.relation_types.is_empty() {
        let relation_types =
            serde_json::to_string(&request.ontology_schema.relation_types).unwrap_or_default();
        meta.insert("ontology_relations".to_string(), relation_types);
    }
    meta
}

fn manifest_entry(
    snapshot: &SourceSnapshot,
    nodes: &[GraphNodeRow],
    edges: &[GraphEdgeRow],
) -> ManifestEntry {
    let (node_ids, node_types) = node_index(nodes);
    let (edge_ids, edge_types) = edge_index(edges);
    ManifestEntry {
        path: snapshot.path.clone(),
        content_hash: snapshot.content_hash.clone(),
        language: snapshot.language.clone().unwrap_or_default(),
        partition_id: hash::partition_id(&snapshot.path),
        artifact_key: None,
        node_ids,
        edge_ids,
        node_types,
        edge_types,
        node_count: nodes.len(),
        edge_count: edges.len(),
        // Raw partitions are content-addressed. Keep their payload deterministic;
        // generation metadata owns wall-clock publication timestamps.
        materialized_at: "unix:0".to_string(),
    }
}

mod rows;
use rows::*;
#[cfg(test)]
mod tests;
#[cfg(test)]
pub(crate) use tests::sample_partition;
