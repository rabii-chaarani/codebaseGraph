use crate::protocol::{NativeManifest, NativeSyntaxMaterializationRequest, OntologySchema};
use std::{
    fs,
    path::{Path, PathBuf},
};
pub(super) fn scanned_source(root: &Path, source: &str) -> (PathBuf, PathBuf) {
    let source_root = root.join("repository");
    let state_root = root.join("state");
    fs::create_dir_all(source_root.join("src")).unwrap();
    fs::create_dir_all(&state_root).unwrap();
    fs::write(source_root.join("src/lib.rs"), source).unwrap();
    (source_root, state_root)
}
pub(super) fn request(
    source_root: &Path,
    state_root: &Path,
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
        ontology_schema: OntologySchema::default(),
        previous_manifest,
        profiles: Vec::new(),
        excluded_parts: Vec::new(),
        include_patterns: Vec::new(),
        exclude_patterns: Vec::new(),
        ignore_patterns: Vec::new(),
        candidate_paths,
        artifact_root: state_root
            .parent()
            .unwrap_or(state_root)
            .join("artifacts")
            .to_string_lossy()
            .into_owned(),
        db_path: state_root.join("graph.ldb").to_string_lossy().into_owned(),
        include_fts: false,
        schema_statements: Vec::new(),
        staging_dir: state_root.join("staging").to_string_lossy().into_owned(),
        atomic_rebuild: false,
        strict: true,
        parallel: false,
        spill_chunk_mib: 32,
        max_parallelism: 2,
        progress: false,
    }
}
