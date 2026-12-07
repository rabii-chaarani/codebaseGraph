use crate::storage::maintenance::inspection::validation::{ArtifactFacts, Span};

impl Default for ArtifactFacts {
    fn default() -> Self {
        Self {
            key: [0; 32],
            payload_digest: [0; 32],
            partition: Span::default(),
            producer_tokens: true,
            typed_numbers: true,
            stable_numbers: true,
            metadata_keys_sorted: true,
            declared_nodes: 0,
            declared_edges: 0,
            actual_nodes: 0,
            actual_edges: 0,
            path: Span::default(),
            partition_id: Span::default(),
        }
    }
}
