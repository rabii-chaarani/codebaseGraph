use super::Scanner;
use crate::storage::maintenance::inspection::validation::{ByteSource, ValidationIssue};

mod declared;
mod fields;

const NAMES: &[&str] = &[
    "path",
    "content_hash",
    "language",
    "partition_id",
    "artifact_key",
    "node_ids",
    "edge_ids",
    "node_types",
    "edge_types",
    "node_count",
    "edge_count",
    "materialized_at",
];
const REQUIRED: u64 = 0b111 | (1 << 3) | (1 << 4) | (1 << 9) | (1 << 10) | (1 << 11);

impl<S: ByteSource + ?Sized> Scanner<'_, S> {
    pub(in crate::storage::maintenance::inspection::validation::artifact) fn entry(
        &mut self,
    ) -> Result<(), ValidationIssue> {
        self.object(NAMES, REQUIRED, fields::scan)
    }
}
