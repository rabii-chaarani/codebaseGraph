//! Format-2 field order for the independent typed serialization oracle.
use crate::protocol::ManifestEntry;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Clone, Deserialize, Serialize)]
pub(super) struct Partition {
    pub(super) entry: ManifestEntry,
    pub(super) nodes: Vec<Node>,
    pub(super) edges: Vec<Edge>,
}

#[derive(Clone, Deserialize, Serialize)]
pub(super) struct Node {
    pub(super) id: String,
    pub(super) table: String,
    pub(super) label: String,
    pub(super) kind: String,
    pub(super) language: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) grammar_version: Option<String>,
    pub(super) path: String,
    pub(super) qualified_name: String,
    pub(super) scope_id: String,
    pub(super) line_start: Option<i64>,
    pub(super) line_end: Option<i64>,
    pub(super) byte_start: Option<i64>,
    pub(super) byte_end: Option<i64>,
    pub(super) tree_sitter_node_type: String,
    pub(super) capture_name: String,
    pub(super) summary: String,
    pub(super) metadata: Value,
}

#[derive(Clone, Deserialize, Serialize)]
pub(super) struct Edge {
    pub(super) id: String,
    pub(super) edge_type: String,
    pub(super) source_id: String,
    pub(super) target_id: String,
    pub(super) kind: String,
    pub(super) confidence: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) field_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) child_index: Option<i64>,
    pub(super) line_start: Option<i64>,
    pub(super) line_end: Option<i64>,
    pub(super) byte_start: Option<i64>,
    pub(super) byte_end: Option<i64>,
    pub(super) metadata: Value,
}
