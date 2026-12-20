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

#[cfg(test)]
pub(crate) fn test_request(
    source_root: &std::path::Path,
    state_root: &std::path::Path,
    artifact_root: &std::path::Path,
    previous_manifest: Option<NativeManifest>,
    candidate_paths: Vec<String>,
) -> NativeSyntaxMaterializationRequest {
    NativeSyntaxMaterializationRequest {
        source_root: source_root.to_string_lossy().into_owned(),
        repository_label: "execution-test".to_string(),
        mode: "changed".to_string(),
        parser_version: "test".to_string(),
        manifest_schema_version: 1,
        ontology: "code_ontology_v1".to_string(),
        previous_manifest,
        candidate_paths,
        artifact_root: artifact_root.to_string_lossy().into_owned(),
        db_path: state_root.join("graph.ldb").to_string_lossy().into_owned(),
        staging_dir: state_root.join("staging").to_string_lossy().into_owned(),
        strict: true,
        spill_chunk_mib: 32,
        max_parallelism: 2,
        ..Default::default()
    }
}
