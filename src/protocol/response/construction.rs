use super::{
    BTreeMap, GraphSummary, ManifestDiff, ManifestEntry, NativeSyntaxMaterializationResponse,
    ProgressEvent, SourceSnapshot,
};

impl NativeSyntaxMaterializationResponse {
    pub fn skipped(
        snapshots: BTreeMap<String, SourceSnapshot>,
        diff: ManifestDiff,
        diagnostics: Vec<String>,
        progress_events: Vec<ProgressEvent>,
        phase_timings: BTreeMap<String, f64>,
    ) -> Self {
        Self {
            progress_events,
            skipped: true,
            ..Self::empty(snapshots, diff, diagnostics, phase_timings)
        }
    }

    fn empty(
        snapshots: BTreeMap<String, SourceSnapshot>,
        diff: ManifestDiff,
        diagnostics: Vec<String>,
        phase_timings: BTreeMap<String, f64>,
    ) -> Self {
        Self {
            snapshots,
            diff,
            diagnostics,
            phase_timings,
            ..Self::default()
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn from_parts(
        snapshots: BTreeMap<String, SourceSnapshot>,
        diff: ManifestDiff,
        diagnostics: Vec<String>,
        rebuilt_entries: BTreeMap<String, ManifestEntry>,
        materialized_entries: BTreeMap<String, ManifestEntry>,
        graph_summary: GraphSummary,
        staging: crate::staging_writer::StagingResult,
        phase_timings: BTreeMap<String, f64>,
    ) -> Self {
        let phase_high_water_marks = BTreeMap::from([(
            "staging".to_string(),
            u64::try_from(staging.high_water_bytes).unwrap_or(u64::MAX),
        )]);
        let spill_bytes = staging.spill_bytes;
        Self {
            rebuilt_entries,
            materialized_entries,
            copy_statements: staging.copy_statements,
            node_rows: staging.node_rows,
            edge_rows: staging.edge_rows,
            connector_rows: staging.connector_rows,
            copy_calls: staging.copy_calls,
            graph_summary,
            phase_high_water_marks,
            spill_bytes,
            ..Self::empty(snapshots, diff, diagnostics, phase_timings)
        }
    }
}
