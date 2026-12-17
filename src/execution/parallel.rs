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
const ARTIFACT_STREAM_WORKING_BYTES: u64 = (2 * 64 * 1024) + (2 * 8 * 1024);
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
    let mut stats = ExecutionPlanStats::default();
    if worker_count > 1 {
        let mut result_slots = Vec::new();
        result_slots.try_reserve(worker_count).map_err(|error| {
            NativeError::Io(std::io::Error::other(format!(
                "failed to reserve parallel result window: {error}"
            )))
        })?;
        result_slots.resize_with(worker_count, || None);
        let (job_tx, job_rx) = mpsc::sync_channel::<usize>(worker_count);
        let (result_tx, result_rx) =
            mpsc::sync_channel::<(usize, Result<PartitionBuildResult, NativeError>)>(worker_count);
        let job_rx = Mutex::new(job_rx);
        thread::scope(|scope| {
            let mut handles = Vec::with_capacity(worker_count);
            for _ in 0..worker_count {
                let artifact_store = artifact_store.clone();
                let job_rx = &job_rx;
                let result_tx = result_tx.clone();
                handles.push(scope.spawn(move || {
                    loop {
                        let index = match job_rx
                            .lock()
                            .map_err(|_| {
                                NativeError::InvalidInput(
                                    "parallel parser job lock was poisoned".to_string(),
                                )
                            })?
                            .recv()
                        {
                            Ok(index) => index,
                            Err(_) => break,
                        };
                        let result = (
                            index,
                            build_partition_for_path_with_workers(
                                scan,
                                &rebuild_paths[index],
                                &artifact_store,
                            ),
                        );
                        if result_tx.send(result).is_err() {
                            break;
                        }
                    }
                    Ok::<_, NativeError>(())
                }));
            }
            drop(result_tx);

            let initially_dispatched = worker_count.min(rebuild_paths.len());
            for index in 0..initially_dispatched {
                job_tx.send(index).map_err(|_| {
                    NativeError::InvalidInput("parallel parser job queue closed".to_string())
                })?;
            }
            let mut next_dispatch = initially_dispatched;
            let mut next_consume = 0usize;
            while next_consume < rebuild_paths.len() {
                let (index, result) = result_rx.recv().map_err(|_| {
                    NativeError::InvalidInput("parallel parser result queue closed".to_string())
                })?;
                let slot = index % worker_count;
                if result_slots[slot].is_some() {
                    return Err(NativeError::InvalidInput(
                        "parallel parser result window overflowed".to_string(),
                    ));
                }
                result_slots[slot] = Some(result);

                while result_slots[next_consume % worker_count].is_some() {
                    let result = result_slots[next_consume % worker_count]
                        .take()
                        .expect("checked result slot should be populated")?;
                    stats.high_water_bytes = stats.high_water_bytes.max(
                        result
                            .accounted_bytes
                            .saturating_mul(worker_count as u64)
                            .saturating_add(transient_plan_bytes),
                    );
                    consume(next_consume, result)?;
                    next_consume += 1;
                    if next_dispatch < rebuild_paths.len() {
                        job_tx.send(next_dispatch).map_err(|_| {
                            NativeError::InvalidInput(
                                "parallel parser job queue closed".to_string(),
                            )
                        })?;
                        next_dispatch += 1;
                    }
                    if next_consume == rebuild_paths.len() {
                        break;
                    }
                }
            }
            drop(job_tx);
            for handle in handles {
                handle.join().map_err(|_| {
                    NativeError::InvalidInput("parallel parser panicked".to_string())
                })??;
            }
            Ok::<_, NativeError>(())
        })?;
        return Ok(stats);
    }

    for (index, path) in rebuild_paths.iter().enumerate() {
        let result = build_partition_for_path_with_workers(scan, path, artifact_store)?;
        stats.high_water_bytes = stats
            .high_water_bytes
            .max(result.accounted_bytes.saturating_add(transient_plan_bytes));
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
use memory::partition_accounted_bytes;
fn checked_add_strings<const N: usize>(mut bytes: u64, strings: [&String; N]) -> Option<u64> {
    for value in strings {
        bytes = bytes.checked_add(value.len() as u64)?;
    }
    Some(bytes)
}

#[cfg(test)]
#[test]
fn worker_limit_handles_empty_and_disabled_pools() {
    assert_eq!(worker_limit(true, 8, 0), 0);
    assert_eq!(worker_limit(true, 0, 2), 1);
    assert_eq!(worker_limit(false, 8, 2), 1);
}
#[cfg(test)]
mod tests;
#[cfg(test)]
#[test]
fn partition_budget_saturates_at_the_stream_buffer() {
    assert_eq!(
        memory::partition_working_bytes(0, 0),
        ARTIFACT_STREAM_WORKING_BYTES
    );
    assert_eq!(memory::partition_working_bytes(u64::MAX - 1, 1), u64::MAX);
}
#[cfg(test)]
#[test]
fn snapshot_lookup_reports_the_missing_path() {
    let profiles = Vec::new();
    assert!(resolve::find_profile(&profiles, "python", "lost.py")
        .unwrap_err()
        .to_string()
        .contains("lost.py"));
}
