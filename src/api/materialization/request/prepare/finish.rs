use super::*;
impl From<Inputs<'_>> for NativeSyntaxMaterializationRequest {
    fn from(inputs: Inputs<'_>) -> Self {
        NativeSyntaxMaterializationRequest {
            source_root: inputs.source_root.to_string_lossy().to_string(),
            repository_label: inputs.paths.repo_name,
            mode: inputs.options.mode.clone(),
            parser_version: "native-rust-cli-v1".to_string(),
            manifest_schema_version: MATERIALIZATION_MANIFEST_SCHEMA_VERSION,
            ontology: "code_ontology_v1".to_string(),
            ontology_schema: Default::default(),
            previous_manifest: inputs.previous_manifest,
            profiles: Vec::new(),
            excluded_parts: default_excluded_parts(),
            include_patterns: inputs.rules.include_patterns,
            exclude_patterns: inputs.rules.exclude_patterns,
            ignore_patterns: inputs.ignore_patterns,
            candidate_paths: inputs.candidate_paths,
            artifact_root: state_path(&inputs.paths.state_dir, "artifacts"),
            db_path: inputs.db_path.to_string_lossy().to_string(),
            include_fts: inputs.options.include_fts,
            schema_statements: Vec::new(),
            staging_dir: state_path(&inputs.paths.state_dir, "native-staging"),
            atomic_rebuild: true,
            strict: true,
            parallel: inputs.options.parallel,
            spill_chunk_mib: inputs.limits.0,
            max_parallelism: inputs.limits.1,
            progress: inputs.options.progress,
        }
    }
}
fn state_path(dir: &Path, name: &str) -> String {
    dir.join(name).to_string_lossy().into_owned()
}
