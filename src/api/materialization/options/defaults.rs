use super::*;
impl Default for MaterializeOptions {
    fn default() -> Self {
        Self {
            native_request: None,
            native_request_unbound: false,
            source_root: None,
            config: None,
            db: None,
            manifest: None,
            storage_root: None,
            mode: String::new(),
            include_fts: false,
            use_git: false,
            git_diff: false,
            git_base: None,
            include_patterns: Vec::new(),
            exclude_patterns: Vec::new(),
            candidate_paths: Vec::new(),
            parallel: true,
            spill_chunk_mib: None,
            max_parallelism: None,
            progress: false,
            plan_only: false,
            supervised: false,
            intent: MaterializationIntent::ExplicitBuild,
        }
    }
}
