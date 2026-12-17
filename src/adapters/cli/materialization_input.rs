use crate::adapters::cli::format::{materialize_help, plan_help, watch_help};
use crate::api::{MaterializationRequest, OutputFormat, RepoSelector};
use std::path::PathBuf;

#[derive(Clone, Debug)]
pub(crate) struct MaterializeOptions {
    pub(crate) native_request: Option<PathBuf>,
    pub(crate) source_root: Option<PathBuf>,
    pub(crate) config: Option<PathBuf>,
    pub(crate) db: Option<PathBuf>,
    pub(crate) manifest: Option<PathBuf>,
    pub(crate) mode: String,
    pub(crate) include_fts: bool,
    pub(crate) use_git: bool,
    pub(crate) git_diff: bool,
    pub(crate) git_base: Option<String>,
    pub(crate) include_patterns: Vec<String>,
    pub(crate) exclude_patterns: Vec<String>,
    pub(crate) candidate_paths: Vec<String>,
    pub(crate) parallel: bool,
    pub(crate) spill_chunk_mib: Option<u64>,
    pub(crate) max_parallelism: Option<usize>,
    pub(crate) progress: bool,
    pub(crate) help: bool,
    pub(crate) json_output: bool,
}

mod defaults;
mod flags;
mod limits;
mod parse;
mod paths;
mod selection;
pub(in crate::adapters::cli) fn materialize_like_help(command_name: &str) -> &'static str {
    match command_name {
        "plan" => plan_help(),
        "watch" => watch_help(),
        _ => materialize_help(),
    }
}

fn selector(options: &MaterializeOptions) -> RepoSelector {
    RepoSelector {
        repo_root: options.source_root.clone(),
        config_path: options.config.clone(),
        db_path: options.db.clone(),
        manifest_path: options.manifest.clone(),
    }
}
pub(in crate::adapters::cli) fn materialize_request(
    options: &MaterializeOptions,
    output_format: OutputFormat,
) -> MaterializationRequest {
    MaterializationRequest {
        repo: selector(options),
        native_request_path: options.native_request.clone(),
        source_root: options
            .source_root
            .as_ref()
            .map(|path| path.to_string_lossy().to_string()),
        mode: options.mode.clone(),
        include_fts: options.include_fts,
        use_git: options.use_git,
        git_diff: options.git_diff,
        git_base: options.git_base.clone(),
        include_patterns: options.include_patterns.clone(),
        exclude_patterns: options.exclude_patterns.clone(),
        candidate_paths: options.candidate_paths.clone(),
        parallel: options.parallel,
        spill_chunk_mib: options.spill_chunk_mib,
        max_parallelism: options.max_parallelism,
        progress: options.progress,
        output_format,
    }
}

#[cfg(test)]
mod tests;
