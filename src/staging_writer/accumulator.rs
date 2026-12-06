mod finish;
mod output;
mod records;
mod schema;
mod workspace;

use self::records::RawRecord;
use self::schema::RelationConstraints;
use self::workspace::RunWorkspace;
use super::rows::{edge_fields, node_fields};
use super::spill::{SortedSpool, SpillMetrics};
use crate::error::NativeError;
use crate::partition_builder::GraphPartition;
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

#[cfg(test)]
const DEFAULT_SPILL_CHUNK_BYTES: usize = 32 * 1024 * 1024;
static RUN_SEQUENCE: AtomicU64 = AtomicU64::new(0);

pub(crate) struct StagingAccumulator {
    staging_dir: PathBuf,
    run_workspace: RunWorkspace,
    chunk_limit: usize,
    output_chunk_limit: usize,
    raw_records: Option<SortedSpool<RawRecord>>,
    next_source_order: u64,
    pending_error: Option<NativeError>,
    relation_constraints: RelationConstraints,
    metrics: SpillMetrics,
    // Last owner: actual legacy source admission survives all spool/output
    // owners and transfers to StagingResult through native COPY/loader close.
    legacy_staging: Option<
        std::sync::Arc<crate::storage::maintenance::legacy::guard::LegacyStagingProducerGuard>,
    >,
}

impl StagingAccumulator {
    #[cfg(test)]
    pub(crate) fn new(staging_dir: &str) -> Self {
        match Self::with_chunk_limit(staging_dir, DEFAULT_SPILL_CHUNK_BYTES) {
            Ok(accumulator) => accumulator,
            Err(error) => Self::failed(staging_dir, DEFAULT_SPILL_CHUNK_BYTES, error),
        }
    }

    #[cfg(test)]
    pub(crate) fn with_chunk_limit(
        staging_dir: &str,
        chunk_limit: usize,
    ) -> Result<Self, NativeError> {
        Self::with_limits(staging_dir, chunk_limit, chunk_limit)
    }

    pub(crate) fn with_limits(
        staging_dir: &str,
        chunk_limit: usize,
        output_chunk_limit: usize,
    ) -> Result<Self, NativeError> {
        let staging_dir = PathBuf::from(staging_dir);
        let legacy_staging =
            crate::storage::maintenance::legacy::guard::before_staging_producer(&staging_dir)?
                .map(std::sync::Arc::new);
        let sequence = RUN_SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let run_root = staging_dir.join(format!(".runs-{}-{sequence}", std::process::id()));
        let metrics = SpillMetrics::default();
        let raw_records = SortedSpool::new(&run_root, "staged", chunk_limit, metrics.clone())?;
        let mut run_workspace = RunWorkspace::new(run_root);
        run_workspace.defer_disposal |= legacy_staging.is_some();
        Ok(Self {
            staging_dir,
            run_workspace,
            chunk_limit,
            output_chunk_limit,
            raw_records: Some(raw_records),
            next_source_order: 0,
            pending_error: None,
            relation_constraints: RelationConstraints::from_declared_schema(),
            metrics,
            legacy_staging,
        })
    }

    #[cfg(test)]
    fn failed(staging_dir: &str, chunk_limit: usize, error: NativeError) -> Self {
        let staging_dir = PathBuf::from(staging_dir);
        let sequence = RUN_SEQUENCE.fetch_add(1, Ordering::Relaxed);
        Self {
            run_workspace: RunWorkspace {
                path: staging_dir.join(format!(".runs-{}-{sequence}", std::process::id())),
                // Failed initialization created no outputs to own or remove.
                defer_disposal: true,
            },
            staging_dir,
            chunk_limit,
            output_chunk_limit: chunk_limit,
            raw_records: None,
            next_source_order: 0,
            pending_error: Some(error),
            relation_constraints: RelationConstraints::from_declared_schema(),
            metrics: SpillMetrics::default(),
            legacy_staging: None,
        }
    }

    pub(crate) fn add_partition(&mut self, partition: &GraphPartition) {
        self.add_partition_filtered(partition, &BTreeSet::new(), &BTreeSet::new());
    }

    pub(crate) fn add_partition_filtered(
        &mut self,
        partition: &GraphPartition,
        retained_nodes: &BTreeSet<String>,
        retained_edges: &BTreeSet<String>,
    ) {
        if self.pending_error.is_some() {
            return;
        }
        for node in &partition.nodes {
            let source_order = match self.take_source_order() {
                Ok(order) => order,
                Err(error) => {
                    self.pending_error = Some(error);
                    return;
                }
            };
            if let Err(error) = self.push_raw(&RawRecord::NodeType {
                id: node.id.clone(),
                table: node.table.clone(),
                source_order,
            }) {
                self.pending_error = Some(error);
                return;
            }
            if retained_nodes.contains(&node.id) {
                continue;
            }
            let row = node_fields(
                node,
                (node.table == "File").then_some(partition.entry.content_hash.as_str()),
            );
            if let Err(error) = self.push_raw(&RawRecord::Node {
                table: node.table.clone(),
                id: node.id.clone(),
                source_order,
                row,
            }) {
                self.pending_error = Some(error);
                return;
            }
        }
        for edge in &partition.edges {
            if retained_edges.contains(&edge.id) {
                continue;
            }
            let source_order = match self.take_source_order() {
                Ok(order) => order,
                Err(error) => {
                    self.pending_error = Some(error);
                    return;
                }
            };
            if let Err(error) = self.push_raw(&RawRecord::Edge {
                table: edge.edge_type.clone(),
                id: edge.id.clone(),
                source_order,
                row: edge_fields(edge),
            }) {
                self.pending_error = Some(error);
                return;
            }
        }
    }

    fn take_source_order(&mut self) -> Result<u64, NativeError> {
        let order = self.next_source_order;
        self.next_source_order = self
            .next_source_order
            .checked_add(1)
            .ok_or_else(|| NativeError::InvalidInput("staging source order overflow".into()))?;
        Ok(order)
    }

    fn push_raw(&mut self, record: &RawRecord) -> Result<(), NativeError> {
        self.raw_records
            .as_mut()
            .ok_or_else(|| {
                NativeError::InvalidInput("staging record spool was not initialized".to_string())
            })?
            .push(record)
    }
}

#[cfg(test)]
#[path = "accumulator/tests/output.rs"]
mod output_tests;
