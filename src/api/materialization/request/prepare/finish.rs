use super::*;
impl From<Inputs<'_>> for NativeSyntaxMaterializationRequest {
    fn from(inputs: Inputs<'_>) -> Self {
        NativeSyntaxMaterializationRequest {
            source_root: inputs.source_root.to_string_lossy().to_string(),
            repository_label: inputs.paths.repo_name,
            mode: inputs.options.mode.clone(),
            excluded_parts: default_excluded_parts(),
            include_patterns: inputs.rules.include_patterns,
            exclude_patterns: inputs.rules.exclude_patterns,
            ignore_patterns: inputs.ignore_patterns,
            candidate_paths: inputs.candidate_paths,
            parallel: inputs.options.parallel,
            spill_chunk_mib: inputs.limits.0,
            max_parallelism: inputs.limits.1,
            progress: inputs.options.progress,
        }
    }
}
