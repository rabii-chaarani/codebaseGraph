use super::*;

pub(super) fn assemble(
    scan: scan::SourceScan,
    staged: staged::Staged,
    timings: BTreeMap<String, f64>,
    digest: String,
    metrics: metrics::Metrics,
) -> NativeSyntaxMaterializationResponse {
    let graph_summary = counts(&staged.rows);
    let mut response = NativeSyntaxMaterializationResponse::from_parts(
        scan.snapshots,
        scan.diff,
        scan.diagnostics,
        staged.entries.rebuilt,
        staged.entries.materialized,
        graph_summary,
        staged.rows,
        timings,
    );
    response.progress_events = staged.entries.events.0.into_values().collect();
    response.artifacts_reused = staged.reused;
    response.artifacts_rebuilt = staged.rebuilt;
    response.graph_build_digest = Some(digest);
    summary::apply(&mut response, metrics, staged.parse_bytes);
    response
}
fn counts(staging: &staging_writer::StagingResult) -> GraphSummary {
    GraphSummary {
        node_count: staging.unique_node_count,
        edge_count: staging.unique_edge_count,
    }
}
