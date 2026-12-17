mod construction;

use super::maintenance::MaintenanceSummary;
use super::manifest::{ManifestDiff, ManifestEntry, SearchBackendMetadata, SourceSnapshot};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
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
