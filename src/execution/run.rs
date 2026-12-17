use super::parallel::build_execution_plan;
use super::timing::elapsed_seconds;
use crate::artifact_store::{ArtifactExpectations, ArtifactStore};
use crate::error::NativeError;
use crate::partition_builder::GraphPartition;
use crate::protocol::{
    GraphSummary, ManifestEntry, NativeSyntaxMaterializationRequest,
    NativeSyntaxMaterializationResponse, ProgressEvent,
};
use crate::{scan, search_index, staging_writer};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::time::Instant;

#[cfg(test)]
thread_local! {
    static OPERATION_FINISHED_HOOK: std::cell::RefCell<Option<Box<dyn FnOnce()>>> = const { std::cell::RefCell::new(None) };
}

pub fn execute_materialization_pipeline(
    request: &NativeSyntaxMaterializationRequest,
) -> Result<NativeSyntaxMaterializationResponse, NativeError> {
    // Keep use ownership over scan, artifact persistence, sidecar construction,
    // native helper lifetimes and final result assembly.
    let _artifact_use =
        crate::storage::maintenance::lifecycle::ownership::ArtifactUseLease::acquire_shared(
            &request.resolved_artifact_root(),
        )?;
    let _database_use =
        crate::storage::maintenance::lifecycle::ownership::DatabaseUseLease::acquire_shared(
            Path::new(&request.db_path),
        )?;
    let mut phase_timings = BTreeMap::new();
    let scan_started = Instant::now();
    let scan = scan::scan_sources(request)?;
    phase_timings.insert("scan_seconds".to_string(), elapsed_seconds(scan_started));
    let result = execute_scanned_materialization(scan, phase_timings);
    #[cfg(test)]
    OPERATION_FINISHED_HOOK.with(|hook| {
        if let Some(hook) = hook.borrow_mut().take() {
            hook();
        }
    });
    result
}

fn execute_scanned_materialization(
    scan: scan::SourceScan,
    mut phase_timings: BTreeMap<String, f64>,
) -> Result<NativeSyntaxMaterializationResponse, NativeError> {
    let request = &scan.input;
    // A write invocation always assembles a complete candidate generation. Even a
    // source no-op must validate/reuse every artifact,
    // and produce a self-contained database that can be published atomically.
    fs::create_dir_all(&request.staging_dir)?;
    let artifact_store = ArtifactStore::new(request.resolved_artifact_root());
    let spill_chunk_bytes = limits::spill_bytes(request.spill_chunk_mib)?;
    let mut staging_accumulator = staging_writer::StagingAccumulator::with_limits(
        &request.staging_dir,
        spill_chunk_bytes,
        spill_chunk_bytes,
    )?;
    let materialization_paths = scan.supported.keys().cloned().collect::<Vec<_>>();
    let materialization_total = materialization_paths.len();

    let mut parse_diagnostics = Vec::new();
    let mut parse_seconds = 0.0;
    let mut graph_build_seconds = 0.0;
    let mut staging_seconds = 0.0;
    // Keep only the latest frame per phase. Long-running MCP builds stream their
    // progress separately; the materialization result must not retain a history
    // proportional to the number of source files.
    let mut progress_events = BTreeMap::new();
    let mut planned_entries = BTreeMap::new();
    let mut transient_partitions = Vec::new();
    transient_partitions
        .try_reserve_exact(materialization_total)
        .map_err(|error| {
            NativeError::Io(std::io::Error::other(format!(
                "failed to reserve transient artifact slots: {error}"
            )))
        })?;
    transient_partitions.resize_with(materialization_total, || None);
    let mut parsed_paths = BTreeSet::new();
    let mut artifacts_reused = 0usize;
    let mut artifacts_rebuilt = 0usize;

    let execution_stats = build_execution_plan(
        &scan,
        &materialization_paths,
        &artifact_store,
        |index, result| {
            parse_seconds += result.parse_seconds;
            graph_build_seconds += result.graph_build_seconds;
            parse_diagnostics.extend(result.diagnostics);
            if result.reused_artifact {
                artifacts_reused += 1;
            } else {
                artifacts_rebuilt += 1;
                parsed_paths.insert(result.partition.entry.path.clone());
            }
            if request.progress {
                progress_events.insert(
                    "parsed".to_string(),
                    ProgressEvent {
                        phase: "parsed".to_string(),
                        current: index + 1,
                        total: materialization_total,
                        path: Some(result.partition.entry.path.clone()),
                    },
                );
            }
            if let Some(transient) = result.transient {
                transient_partitions[index] = Some(transient);
            }
            planned_entries.insert(
                result.partition.entry.path.clone(),
                result.partition.entry.compact(),
            );
            Ok(())
        },
    )?;

    phase_timings.insert("parse_seconds".to_string(), parse_seconds);
    phase_timings.insert("graph_build_seconds".to_string(), graph_build_seconds);

    let scan::SourceScan {
        input: request,
        profiles,
        snapshots,
        supported,
        mut diagnostics,
        diff,
    } = scan;
    diagnostics.extend(parse_diagnostics);
    let mut materialized_entries = BTreeMap::new();
    let mut rebuilt_entries = BTreeMap::new();
    for (index, path) in materialization_paths.iter().enumerate() {
        let transient = transient_partitions[index].take();
        let partition = if let Some(transient) = transient.as_ref() {
            let snapshot = &supported[path];
            transient.load(&ArtifactExpectations {
                path,
                content_hash: &snapshot.content_hash,
                language: snapshot.language.as_deref().unwrap_or_default(),
            })?
        } else {
            load_planned_partition(&supported, path, &planned_entries, &artifact_store)?
        };
        let compact_entry = partition.entry.clone().compact();
        materialized_entries.insert(path.clone(), compact_entry.clone());
        if parsed_paths.contains(path) {
            rebuilt_entries.insert(path.clone(), compact_entry);
        }
        let staging_started = Instant::now();
        staging_accumulator.add_partition(&partition);
        drop(transient);
        staging_seconds += elapsed_seconds(staging_started);
        if request.progress {
            progress_events.insert(
                "staged".to_string(),
                ProgressEvent {
                    phase: "staged".to_string(),
                    current: index + 1,
                    total: materialization_total,
                    path: Some(partition.entry.path.clone()),
                },
            );
        }
    }

    let staging_started = Instant::now();
    let staging = staging_accumulator.finish()?;
    staging_seconds += elapsed_seconds(staging_started);
    phase_timings.insert("staging_seconds".to_string(), staging_seconds);

    let graph_summary = GraphSummary {
        node_count: staging.unique_node_count,
        edge_count: staging.unique_edge_count,
    };
    let graph_build_digest = request.graph_build_compatibility_digest()?;
    // The scan's supported-source index and planner maps are no longer needed.
    // Release them before entering native database loading; only compact result
    // data and the small COPY statement list cross that phase boundary.
    drop(supported);
    drop(profiles);
    drop(materialization_paths);
    drop(planned_entries);
    drop(parsed_paths);
    drop(artifact_store);

    let mut search_backend = None;
    let mut search_spill_bytes = 0_u64;
    let mut search_high_water_bytes = None;
    if request.include_fts {
        let search_started = Instant::now();
        let search = search_index::build(search_index::SearchIndexBuildRequest {
            db_path: Path::new(&request.db_path),
            staging_dir: Path::new(&request.staging_dir),
            chunk_bytes: spill_chunk_bytes,
        })?;
        search_backend = Some(search.metadata);
        search_spill_bytes = search.spill_bytes;
        search_high_water_bytes = Some(search.high_water_bytes);
        phase_timings.insert(
            "search_index_seconds".to_string(),
            elapsed_seconds(search_started),
        );
    }

    let graph_write_started = Instant::now();
    let database_metrics = staging_writer::write_graph_rows(
        &request,
        &staging.copy_statements,
        search_backend.is_some(),
    )?;
    phase_timings.insert(
        "database_write_seconds".to_string(),
        elapsed_seconds(graph_write_started),
    );

    let mut response = NativeSyntaxMaterializationResponse::from_parts(
        snapshots,
        diff,
        diagnostics,
        rebuilt_entries,
        materialized_entries,
        graph_summary,
        staging,
        phase_timings,
    );
    response.progress_events = progress_events.into_values().collect();
    response.artifacts_reused = artifacts_reused;
    response.artifacts_rebuilt = artifacts_rebuilt;
    response.graph_build_digest = Some(graph_build_digest);
    response.search_backend = search_backend;
    response.spill_bytes = response.spill_bytes.saturating_add(search_spill_bytes);
    response
        .phase_high_water_marks
        .insert("parse".to_string(), execution_stats.high_water_bytes);
    if let Some(high_water_bytes) = search_high_water_bytes {
        response
            .phase_high_water_marks
            .insert("search_index".to_string(), high_water_bytes);
    }
    if database_metrics.high_water_bytes > 0 {
        response.phase_high_water_marks.insert(
            "database_write".to_string(),
            database_metrics.high_water_bytes,
        );
    }
    response.database_written = true;
    Ok(response)
}

fn load_planned_partition(
    supported: &BTreeMap<String, crate::protocol::SourceSnapshot>,
    path: &str,
    planned_entries: &BTreeMap<String, ManifestEntry>,
    artifact_store: &ArtifactStore,
) -> Result<GraphPartition, NativeError> {
    let snapshot = supported.get(path).ok_or_else(|| {
        NativeError::InvalidInput(format!(
            "missing scanned source metadata after execution planning: {path}"
        ))
    })?;
    let planned_entry = planned_entries.get(path).ok_or_else(|| {
        NativeError::InvalidInput(format!(
            "missing planned manifest entry after artifact persistence: {path}"
        ))
    })?;
    let artifact_key = planned_entry.artifact_key.as_deref().ok_or_else(|| {
        NativeError::InvalidInput(format!(
            "missing artifact key after execution planning: {path}"
        ))
    })?;
    artifact_store
        .load_partition(
            artifact_key,
            &ArtifactExpectations {
                path,
                content_hash: &snapshot.content_hash,
                language: snapshot.language.as_deref().unwrap_or_default(),
            },
        )?
        .ok_or_else(|| {
            NativeError::InvalidInput(format!(
                "persisted artifact could not be reloaded after execution planning: {path}"
            ))
        })
}

#[cfg(test)]
fn unique_manifest_ids(
    entries: &BTreeMap<String, crate::protocol::ManifestEntry>,
    ids: impl Fn(&crate::protocol::ManifestEntry) -> &[String],
) -> usize {
    entries
        .values()
        .flat_map(|entry| ids(entry).iter().cloned())
        .collect::<BTreeSet<_>>()
        .len()
}

mod limits;
#[cfg(test)]
mod tests;
#[cfg(test)]
#[test]
fn spill_chunk_conversion_checks_platform_overflow() {
    assert_eq!(limits::spill_bytes(1).unwrap(), 1024 * 1024);
    assert!(limits::spill_bytes(u64::MAX).is_err());
}
