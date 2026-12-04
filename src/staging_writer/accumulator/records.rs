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

impl SpillRecord for RawRecord {
    type Key = RawKey;

    fn sort_key(&self) -> Self::Key {
        match self {
            Self::Node {
                table,
                id,
                source_order,
                ..
            } => RawKey::Node(table.clone(), id.clone(), *source_order),
            Self::Edge {
                table,
                id,
                source_order,
                ..
            } => RawKey::Edge(table.clone(), id.clone(), *source_order),
            Self::NodeType {
                id, source_order, ..
            } => RawKey::NodeType(id.clone(), *source_order),
        }
    }

    fn key_bytes(key: &Self::Key) -> usize {
        match key {
            RawKey::Node(table, id, _) | RawKey::Edge(table, id, _) => {
                table.len().saturating_add(id.len())
            }
            RawKey::NodeType(id, _) => id.len(),
        }
    }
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

impl EndpointSide {
    pub(super) fn as_str(self) -> &'static str {
        match self {
            Self::Source => "source",
            Self::Target => "target",
        }
    }
}

#[derive(Debug, Deserialize, Serialize)]
pub(super) struct EndpointRequest {
    pub(super) node_id: String,
    pub(super) relation: String,
    pub(super) edge_id: String,
    pub(super) side: EndpointSide,
}

impl EndpointRequest {
    pub(super) fn missing_error(&self) -> NativeError {
        NativeError::InvalidInput(format!(
            "edge {} references missing {} node {}",
            self.edge_id,
            self.side.as_str(),
            self.node_id
        ))
    }
}

impl SpillRecord for EndpointRequest {
    type Key = (String, String, String, EndpointSide);

    fn sort_key(&self) -> Self::Key {
        (
            self.node_id.clone(),
            self.relation.clone(),
            self.edge_id.clone(),
            self.side,
        )
    }

    fn key_bytes(key: &Self::Key) -> usize {
        key.0
            .len()
            .saturating_add(key.1.len())
            .saturating_add(key.2.len())
    }
}

#[derive(Debug, Deserialize, Serialize)]
pub(super) struct ResolvedEndpoint {
    pub(super) relation: String,
    pub(super) edge_id: String,
    pub(super) side: EndpointSide,
    pub(super) node_type: String,
}

impl SpillRecord for ResolvedEndpoint {
    type Key = (String, String, EndpointSide);

    fn sort_key(&self) -> Self::Key {
        (self.relation.clone(), self.edge_id.clone(), self.side)
    }

    fn key_bytes(key: &Self::Key) -> usize {
        key.0.len().saturating_add(key.1.len())
    }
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

impl SpillRecord for EdgeIdentity {
    type Key = String;

    fn sort_key(&self) -> Self::Key {
        self.id.clone()
    }

    fn key_bytes(key: &Self::Key) -> usize {
        key.len()
    }
}

impl SpillRecord for ConnectorRecord {
    type Key = (String, EndpointSide, String, String, String, String, String);

    fn sort_key(&self) -> Self::Key {
        (
            self.relation.clone(),
            self.side,
            self.from_type.clone(),
            self.to_type.clone(),
            self.from_id.clone(),
            self.to_id.clone(),
            self.role.clone(),
        )
    }

    fn key_bytes(key: &Self::Key) -> usize {
        key.0
            .len()
            .saturating_add(key.2.len())
            .saturating_add(key.3.len())
            .saturating_add(key.4.len())
            .saturating_add(key.5.len())
            .saturating_add(key.6.len())
    }
}
