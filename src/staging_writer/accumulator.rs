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

mod edges;
mod initialize;
mod nodes;
#[cfg(test)]
#[path = "accumulator/tests/output.rs"]
mod output_tests;
mod partition;

#[cfg(test)]
#[test]
fn source_order_overflow_does_not_wrap() {
    let mut order = u64::MAX;
    assert!(partition::take_source_order(&mut order).is_err());
    assert_eq!(order, u64::MAX);
}
