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

fn build_partition_for_path_with_workers(
    scan: &scan::SourceScan,
    path: &str,
    artifact_store: &ArtifactStore,
) -> Result<PartitionBuildResult, NativeError> {
    let Some(snapshot) = scan.supported.get(path) else {
        return Err(NativeError::InvalidInput(format!(
            "missing scanned source for artifact rebuild: {path}"
        )));
    };
    let Some(language) = snapshot.language.as_deref() else {
        return Err(NativeError::InvalidInput(format!(
            "missing language for artifact rebuild: {path}"
        )));
    };
    let Some(profile) = scan
        .profiles
        .iter()
        .find(|profile| profile.language == language)
    else {
        return Err(NativeError::InvalidInput(format!(
            "missing language profile for artifact rebuild: {path}"
        )));
    };

    // A manifest schema upgrade requires one bounded rebuild so the artifact is
    // regenerated under the new schema. Other full-rebuild causes (for example
    // a compatibility-digest change or an explicit full build) may still reuse
    // a byte-compatible raw artifact.
    let previous_entry = scan
        .input
        .previous_manifest
        .as_ref()
        .filter(|manifest| manifest.schema_version == scan.input.manifest_schema_version)
        .and_then(|manifest| manifest.files.get(path));
    build_partition_for_snapshot(
        &scan.input,
        snapshot,
        profile,
        previous_entry,
        artifact_store,
    )
}

fn build_partition_for_snapshot(
    request: &NativeSyntaxMaterializationRequest,
    snapshot: &SourceSnapshot,
    profile: &LanguageProfile,
    previous_entry: Option<&crate::protocol::ManifestEntry>,
    artifact_store: &ArtifactStore,
) -> Result<PartitionBuildResult, NativeError> {
    let artifact_key = ArtifactStore::key_for_request(request, snapshot, Some(profile))?;
    if previous_entry.and_then(|entry| entry.artifact_key.as_deref()) == Some(artifact_key.as_str())
    {
        if let Some(partition) = artifact_store.load_partition(
            &artifact_key,
            &ArtifactExpectations {
                path: &snapshot.path,
                content_hash: &snapshot.content_hash,
                language: snapshot.language.as_deref().unwrap_or_default(),
            },
        )? {
            let accounted_bytes = partition_accounted_bytes(&partition, snapshot.byte_len);
            return Ok(PartitionBuildResult {
                partition,
                diagnostics: Vec::new(),
                parse_seconds: 0.0,
                graph_build_seconds: 0.0,
                reused_artifact: true,
                transient: None,
                accounted_bytes,
            });
        }
    }
    let snapshot = scan::spool_snapshot_for_build(request, snapshot)?;
    let parse_started = Instant::now();
    let mut parse_snapshot = snapshot.clone();
    parse_snapshot.source = Some(read_snapshotted_source(&snapshot)?);
    let parse = parser::parse_file(&parse_snapshot, profile)?;
    drop(parse_snapshot);
    let parse_seconds = elapsed_seconds(parse_started);
    let diagnostics = parse.diagnostics.clone();
    let graph_build_started = Instant::now();
    let mut partition = partition_builder::build_partition(request, &snapshot, parse)?;
    partition.set_artifact_key(artifact_key.clone());
    let accounted_bytes = partition_accounted_bytes(&partition, snapshot.byte_len);
    let graph_build_seconds = elapsed_seconds(graph_build_started);
    let transient = match artifact_store.store_partition(&artifact_key, &partition) {
        Ok(_) => None,
        Err(error) if crate::artifact_store::is_canonical_payload_conflict(&error) => {
            Some(crate::artifact_store::TransientPartition::create(
                Path::new(&request.staging_dir),
                &artifact_key,
                &partition,
            )?)
        }
        Err(error) => return Err(error),
    };
    let mut diagnostics = diagnostics;
    if transient.is_some() {
        diagnostics.push(format!("artifact cache publication conflict for {}; rebuilt from scanned source using a per-run copy; canonical cache preserved", snapshot.path));
    }
    Ok(PartitionBuildResult {
        partition,
        diagnostics,
        parse_seconds,
        graph_build_seconds,
        reused_artifact: false,
        transient,
        accounted_bytes,
    })
}

fn read_snapshotted_source(snapshot: &SourceSnapshot) -> Result<String, NativeError> {
    let source_capacity = usize::try_from(snapshot.byte_len).map_err(|_| {
        NativeError::InvalidInput(format!(
            "source is too large to represent on this platform: {}",
            snapshot.path
        ))
    })?;
    let mut source = String::new();
    source.try_reserve_exact(source_capacity).map_err(|error| {
        NativeError::Io(std::io::Error::other(format!(
            "failed to reserve source buffer: {error}"
        )))
    })?;
    File::open(&snapshot.absolute_path)?.read_to_string(&mut source)?;
    if source.len() as u64 != snapshot.byte_len
        || hash::sha256_file(std::path::Path::new(&snapshot.absolute_path))?
            != snapshot.content_hash
    {
        return Err(NativeError::InvalidInput(format!(
            "source snapshot changed before parsing: {}",
            snapshot.path
        )));
    }
    Ok(source)
}

fn partition_accounted_bytes(
    partition: &partition_builder::GraphPartition,
    source_bytes: u64,
) -> u64 {
    let source_working = source_bytes.saturating_mul(PARSE_WORKING_BYTES_PER_SOURCE_BYTE);
    let partition_bytes = estimate_partition_bytes(partition).unwrap_or(u64::MAX);
    partition_working_bytes(source_working, partition_bytes)
}

fn partition_working_bytes(source_working: u64, partition_bytes: u64) -> u64 {
    source_working
        .checked_add(partition_bytes)
        .and_then(|bytes| bytes.checked_add(ARTIFACT_STREAM_WORKING_BYTES))
        .unwrap_or(u64::MAX)
}

fn estimate_partition_bytes(partition: &partition_builder::GraphPartition) -> Option<u64> {
    let mut bytes = (partition.nodes.len() as u64).checked_mul(NODE_BASE_BYTES)?;
    bytes = bytes.checked_add((partition.edges.len() as u64).checked_mul(EDGE_BASE_BYTES)?)?;
    for node in &partition.nodes {
        bytes = checked_add_strings(
            bytes,
            [
                &node.id,
                &node.table,
                &node.label,
                &node.kind,
                &node.language,
                &node.path,
                &node.qualified_name,
                &node.scope_id,
                &node.tree_sitter_node_type,
                &node.capture_name,
                &node.summary,
            ],
        )?;
        if let Some(grammar_version) = &node.grammar_version {
            bytes = bytes.checked_add(grammar_version.len() as u64)?;
        }
    }
    for edge in &partition.edges {
        bytes = checked_add_strings(
            bytes,
            [
                &edge.id,
                &edge.edge_type,
                &edge.source_id,
                &edge.target_id,
                &edge.kind,
            ],
        )?;
        if let Some(field_name) = &edge.field_name {
            bytes = bytes.checked_add(field_name.len() as u64)?;
        }
    }
    Some(bytes)
}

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
