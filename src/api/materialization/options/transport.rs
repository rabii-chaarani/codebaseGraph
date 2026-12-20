use super::*;
impl MaterializeOptions {
    pub(crate) fn to_request(&self, output_format: OutputFormat) -> MaterializationRequest {
        MaterializationRequest {
            repo: self.selector(),
            native_request_path: self.native_request.clone(),
            source_root: self
                .source_root
                .as_ref()
                .map(|path| path.to_string_lossy().to_string()),
            mode: self.mode.clone(),
            include_fts: self.include_fts,
            use_git: self.use_git,
            git_diff: self.git_diff,
            git_base: self.git_base.clone(),
            include_patterns: self.include_patterns.clone(),
            exclude_patterns: self.exclude_patterns.clone(),
            candidate_paths: self.candidate_paths.clone(),
            parallel: self.parallel,
            spill_chunk_mib: self.spill_chunk_mib,
            max_parallelism: self.max_parallelism,
            progress: self.progress,
            output_format,
        }
    }
}
