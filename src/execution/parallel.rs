mod dispatch;
use super::timing::elapsed_seconds;
use crate::artifact_store::{ArtifactExpectations, ArtifactStore};
use crate::error::NativeError;
use crate::hash;
use crate::parser;
use crate::partition_builder;
use crate::protocol::{LanguageProfile, NativeSyntaxMaterializationRequest, SourceSnapshot};
use crate::scan;
use std::fs::File;
use std::io::Read;
use std::path::Path;
use std::sync::{mpsc, Mutex};
use std::thread;
use std::time::Instant;

const PARSE_WORKING_BYTES_PER_SOURCE_BYTE: u64 = 8;
const ARTIFACT_STREAM_WORKING_BYTES: u64 =
    crate::artifact_store::codec::WORKING_BYTES as u64 + (2 * 64 * 1024) + (2 * 8 * 1024);
const NODE_BASE_BYTES: u64 = 512;
const EDGE_BASE_BYTES: u64 = 384;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct ExecutionPlanStats {
    pub(super) high_water_bytes: u64,
}

pub(super) struct PartitionBuildResult {
    pub(super) partition: partition_builder::GraphPartition,
    pub(super) diagnostics: Vec<String>,
    pub(super) parse_seconds: f64,
    pub(super) graph_build_seconds: f64,
    pub(super) reused_artifact: bool,
    pub(super) transient: Option<crate::artifact_store::TransientPartition>,
    pub(super) accounted_bytes: u64,
}

type Build = Result<PartitionBuildResult, NativeError>;
type Completion = (usize, Build);
struct Plan<'a> {
    scan: &'a scan::SourceScan,
    paths: &'a [String],
    store: &'a ArtifactStore,
    transient: u64,
}
mod ordered;
mod pool;
mod stats;
mod window;
mod worker;
pub(super) fn build_execution_plan(
    scan: &scan::SourceScan,
    rebuild_paths: &[String],
    artifact_store: &ArtifactStore,
    mut consume: impl FnMut(usize, PartitionBuildResult) -> Result<(), NativeError>,
) -> Result<ExecutionPlanStats, NativeError> {
    let request = &scan.input;
    let transient_plan_bytes = crate::artifact_store::TransientPartition::plan_bytes(
        &request.staging_dir,
        scan.supported.keys().map(String::as_str),
    );
    let worker_count = resolved_worker_count(request, rebuild_paths.len());

    let plan = Plan {
        scan,
        paths: rebuild_paths,
        store: artifact_store,
        transient: transient_plan_bytes,
    };
    if worker_count > 1 {
        return pool::run(plan, worker_count, consume);
    }
    let mut stats = ExecutionPlanStats::default();
    for (index, path) in rebuild_paths.iter().enumerate() {
        let result = build_partition_for_path_with_workers(scan, path, artifact_store)?;
        stats.record(result.accounted_bytes, 1, transient_plan_bytes);
        consume(index, result)?;
    }
    Ok(stats)
}
fn resolved_worker_count(request: &NativeSyntaxMaterializationRequest, path_count: usize) -> usize {
    worker_limit(request.parallel, request.max_parallelism, path_count)
}
fn worker_limit(parallel: bool, limit: usize, path_count: usize) -> usize {
    if parallel {
        limit.max(1).min(path_count)
    } else {
        path_count.min(1)
    }
}

mod build;
mod cached;
mod publication;
mod read;
mod resolve;
mod source;
use read::read_snapshotted_source;
use resolve::build_partition_for_path_with_workers;
mod edges;
mod memory;
mod nodes;
use memory::checked_add_strings;
use memory::partition_accounted_bytes;
#[cfg(test)]
mod tests;
