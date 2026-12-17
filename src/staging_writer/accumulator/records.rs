use crate::error::NativeError;
use crate::staging_writer::rows::{EdgeStagedRow, NodeStagedRow};
use crate::staging_writer::spill::SpillRecord;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize)]
pub(super) enum RawRecord {
    Node {
        table: String,
        id: String,
        source_order: u64,
        row: NodeStagedRow,
    },
    Edge {
        table: String,
        id: String,
        source_order: u64,
        row: EdgeStagedRow,
    },
    NodeType {
        id: String,
        table: String,
        source_order: u64,
    },
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(super) enum RawKey {
    Node(String, String, u64),
    Edge(String, String, u64),
    NodeType(String, u64),
}

#[derive(Debug, Deserialize, Serialize)]
pub(super) struct MergedEdge {
    pub(super) table: String,
    pub(super) id: String,
    pub(super) row: EdgeStagedRow,
}

#[derive(Debug, Deserialize, Serialize)]
pub(super) struct ResolvedNodeType {
    pub(super) id: String,
    pub(super) table: String,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub(super) enum EndpointSide {
    Source,
    Target,
}

#[derive(Debug, Deserialize, Serialize)]
pub(super) struct EndpointRequest {
    pub(super) node_id: String,
    pub(super) relation: String,
    pub(super) edge_id: String,
    pub(super) side: EndpointSide,
}

#[derive(Debug, Deserialize, Serialize)]
pub(super) struct ResolvedEndpoint {
    pub(super) relation: String,
    pub(super) edge_id: String,
    pub(super) side: EndpointSide,
    pub(super) node_type: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub(super) struct ConnectorRecord {
    pub(super) relation: String,
    pub(super) side: EndpointSide,
    pub(super) from_type: String,
    pub(super) to_type: String,
    pub(super) from_id: String,
    pub(super) to_id: String,
    pub(super) role: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub(super) struct EdgeIdentity {
    pub(super) id: String,
}

mod connector;
mod endpoint;
mod raw;
#[cfg(test)]
#[test]
fn raw_key_sizes_use_encoded_bytes() {
    assert_eq!(raw::bytes(&RawKey::Node("A".into(), "é".into(), 3)), 3);
    assert_eq!(raw::bytes(&RawKey::NodeType("é".into(), 3)), 2);
}
