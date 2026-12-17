use super::*;
impl EndpointSide {
    pub(in crate::staging_writer::accumulator) fn as_str(self) -> &'static str {
        match self {
            Self::Source => "source",
            Self::Target => "target",
        }
    }
}

impl EndpointRequest {
    pub(in crate::staging_writer::accumulator) fn missing_error(&self) -> NativeError {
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

impl SpillRecord for ResolvedEndpoint {
    type Key = (String, String, EndpointSide);

    fn sort_key(&self) -> Self::Key {
        (self.relation.clone(), self.edge_id.clone(), self.side)
    }

    fn key_bytes(key: &Self::Key) -> usize {
        key.0.len().saturating_add(key.1.len())
    }
}
