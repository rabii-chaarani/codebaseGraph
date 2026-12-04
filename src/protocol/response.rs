use super::maintenance::MaintenanceSummary;
use super::manifest::{ManifestDiff, ManifestEntry, SearchBackendMetadata, SourceSnapshot};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct NativeSyntaxMaterializationResponse {
    pub snapshots: BTreeMap<String, SourceSnapshot>,
    pub diff: ManifestDiff,
    pub diagnostics: Vec<String>,
    pub rebuilt_entries: BTreeMap<String, ManifestEntry>,
    #[serde(default)]
    pub materialized_entries: BTreeMap<String, ManifestEntry>,
    pub copy_statements: Vec<String>,
    pub node_rows: usize,
    pub edge_rows: usize,
    pub connector_rows: usize,
    pub copy_calls: usize,
    pub graph_summary: GraphSummary,
    pub progress_events: Vec<ProgressEvent>,
    pub phase_timings: BTreeMap<String, f64>,
    pub skipped: bool,
    pub database_written: bool,
    #[serde(default)]
    pub storage_format: String,
    #[serde(default)]
    pub active_generation: Option<String>,
    #[serde(default)]
    pub cleanup_pending: bool,
    #[serde(default)]
    pub maintenance: Option<MaintenanceSummary>,
    #[serde(default)]
    pub pending_runs: usize,
    #[serde(default)]
    pub artifacts_reused: usize,
    #[serde(default)]
    pub artifacts_rebuilt: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub graph_build_digest: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub search_backend: Option<SearchBackendMetadata>,
    #[serde(default)]
    pub phase_high_water_marks: BTreeMap<String, u64>,
    #[serde(default)]
    pub spill_bytes: u64,
}

pub type MaterializationResult = NativeSyntaxMaterializationResponse;

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct GraphSummary {
    pub node_count: usize,
    pub edge_count: usize,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ProgressEvent {
    pub phase: String,
    pub current: usize,
    pub total: usize,
    pub path: Option<String>,
}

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
            rebuilt_entries: BTreeMap::new(),
            materialized_entries: BTreeMap::new(),
            copy_statements: Vec::new(),
            node_rows: 0,
            edge_rows: 0,
            connector_rows: 0,
            copy_calls: 0,
            graph_summary: GraphSummary::default(),
            progress_events: Vec::new(),
            phase_timings,
            skipped: false,
            database_written: false,
            storage_format: String::new(),
            active_generation: None,
            cleanup_pending: false,
            maintenance: None,
            pending_runs: 0,
            artifacts_reused: 0,
            artifacts_rebuilt: 0,
            graph_build_digest: None,
            search_backend: None,
            phase_high_water_marks: BTreeMap::new(),
            spill_bytes: 0,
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
