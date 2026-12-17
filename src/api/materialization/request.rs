use super::manifest::read_manifest;
use super::options::{resolved_source_root, MaterializeOptions};
use crate::api::context::RepoPaths;
use crate::protocol::{
    NativeSyntaxMaterializationRequest, MATERIALIZATION_MANIFEST_SCHEMA_VERSION,
};
use std::fs;
use std::path::Path;
#[cfg(test)]
use std::path::PathBuf;
use std::process::Command;

#[derive(Default)]
pub(crate) struct ConfigScanRules {
    pub(crate) include_patterns: Vec<String>,
    pub(crate) exclude_patterns: Vec<String>,
    pub(crate) spill_chunk_mib: Option<u64>,
    pub(crate) max_parallelism: Option<usize>,
}

pub(crate) fn build_request(
    options: &MaterializeOptions,
) -> Result<NativeSyntaxMaterializationRequest, String> {
    Ok(prepare::Inputs::load(options)?.into())
}
mod config;
mod ignore;
mod limits;
mod prepare;
pub(crate) use config::read_materialization_config_rules;
pub(crate) use ignore::read_codebase_graph_ignore;
mod candidates;
mod git;
pub(crate) fn default_excluded_parts() -> Vec<String> {
    [
        ".bzr",
        ".cache",
        ".codebaseGraph",
        ".direnv",
        ".eggs",
        ".git",
        ".hg",
        ".mypy_cache",
        ".nox",
        ".svn",
        ".tox",
        ".venv",
        "dist",
        "node_modules",
        "target",
        "venv",
    ]
    .into_iter()
    .map(str::to_string)
    .collect()
}

#[cfg(test)]
pub(crate) fn request_manifest_path(options: &MaterializeOptions) -> Option<PathBuf> {
    if options.native_request.is_some() {
        return options.manifest.clone();
    }
    let source_root = resolved_source_root(options).unwrap_or_else(|_| PathBuf::from("."));
    Some(
        options
            .manifest
            .clone()
            .unwrap_or_else(|| RepoPaths::derive(&source_root).manifest_path),
    )
}

pub(crate) fn read_request(path: &Path) -> Result<NativeSyntaxMaterializationRequest, String> {
    let text = fs::read_to_string(path)
        .map_err(|error| format!("failed to read native request {}: {error}", path.display()))?;
    serde_json::from_str(&text)
        .map_err(|error| format!("failed to parse native request {}: {error}", path.display()))
}

#[cfg(test)]
mod tests;

#[cfg(test)]
#[test]
fn explicit_parallelism_overrides_configuration() {
    let opts = MaterializeOptions {
        max_parallelism: Some(3),
        ..Default::default()
    };
    let rules = ConfigScanRules {
        max_parallelism: Some(9),
        spill_chunk_mib: Some(8),
        ..Default::default()
    };
    assert_eq!(limits::resolve(&opts, &rules).unwrap(), (8, 3));
}
