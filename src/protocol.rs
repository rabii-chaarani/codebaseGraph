mod maintenance;
mod manifest;
mod request;
mod response;

pub use maintenance::{
    MaintenanceAttempt, MaintenanceAttemptStatus, MaintenanceByteBucket, MaintenanceBytes,
    MaintenanceCategoryBytes, MaintenanceInventoryStatus, MaintenanceSummary,
};
pub use manifest::{
    CaptureMapping, LanguageProfile, ManifestDiff, ManifestEntry, NativeManifest,
    SearchBackendMetadata, SourceSnapshot,
};
pub use request::{
    MaterializationInput, NativeSyntaxMaterializationRequest, OntologyRelationType, OntologySchema,
};
pub use response::{
    GraphSummary, MaterializationResult, NativeSyntaxMaterializationResponse, ProgressEvent,
};

pub(crate) const GRAPH_BUILD_DIGEST_FORMAT_VERSION: u64 = 5;
pub(crate) const PROFILE_COMPATIBILITY_VERSION: u64 = 2;
pub(crate) const MATERIALIZATION_MANIFEST_SCHEMA_VERSION: u64 = 5;
pub(crate) const SEARCH_BACKEND_FORMAT_VERSION: u64 = 1;

#[cfg(test)]
#[path = "protocol/tests/maintenance.rs"]
mod maintenance_summary_tests;
#[cfg(test)]
mod tests;

#[cfg(test)]
pub(crate) fn manifest_entry(path: &str, artifact_key: Option<&str>) -> ManifestEntry {
    ManifestEntry {
        path: path.to_string(),
        content_hash: "hash".to_string(),
        language: "rust".to_string(),
        partition_id: crate::hash::partition_id(path),
        artifact_key: artifact_key.map(str::to_string),
        node_ids: Vec::new(),
        edge_ids: Vec::new(),
        node_types: Default::default(),
        edge_types: Default::default(),
        node_count: 0,
        edge_count: 0,
        materialized_at: "unix:0".to_string(),
    }
}
