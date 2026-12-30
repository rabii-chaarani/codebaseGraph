use super::*;

use super::metrics::Metrics;
pub(super) fn write(
    request: &NativeSyntaxMaterializationRequest,
    staging: &staging_writer::StagingResult,
    spill_chunk_bytes: usize,
    phase_timings: &mut BTreeMap<String, f64>,
) -> Result<Metrics, Failure> {
    let mut metrics = Metrics::default();
    if request.include_fts {
        index(request, spill_chunk_bytes, phase_timings, &mut metrics).map_err(failure::search)?;
    }
    let graph_write_started = Instant::now();
    let database_metrics =
        staging_writer::write_graph_rows(request, staging, metrics.backend.is_some())
            .map_err(failure::database)?;
    phase_timings.insert(
        "database_write_seconds".to_string(),
        elapsed_seconds(graph_write_started),
    );

    metrics.database = database_metrics.high_water_bytes;
    Ok(metrics)
}
fn index(
    request: &NativeSyntaxMaterializationRequest,
    spill_chunk_bytes: usize,
    phase_timings: &mut BTreeMap<String, f64>,
    metrics: &mut Metrics,
) -> Result<(), NativeError> {
    let search_started = Instant::now();
    let search = search_index::build(search_index::SearchIndexBuildRequest {
        db_path: Path::new(&request.db_path),
        staging_dir: Path::new(&request.staging_dir),
        chunk_bytes: spill_chunk_bytes,
    })?;
    metrics.backend = Some(search.metadata);
    metrics.spill = search.spill_bytes;
    metrics.search = Some(search.high_water_bytes);
    phase_timings.insert(
        "search_index_seconds".to_string(),
        elapsed_seconds(search_started),
    );

    Ok(())
}
