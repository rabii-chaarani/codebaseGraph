use super::{MaterializationRequest, OutputFormat, RepoSelector};
pub(crate) fn materialization(
    repo: RepoSelector,
    mode: &str,
    include_fts: bool,
    max_parallelism: Option<usize>,
) -> MaterializationRequest {
    MaterializationRequest {
        repo,
        native_request_path: None,
        source_root: None,
        mode: mode.into(),
        include_fts,
        use_git: false,
        git_diff: false,
        git_base: None,
        include_patterns: Vec::new(),
        exclude_patterns: Vec::new(),
        candidate_paths: Vec::new(),
        parallel: false,
        spill_chunk_mib: None,
        max_parallelism,
        progress: false,
        output_format: OutputFormat::Typed,
    }
}
