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
    let source_root = resolved_source_root(options)?;
    let paths = RepoPaths::derive(&source_root);
    let db_path = options.db.clone().unwrap_or_else(|| paths.db_path.clone());
    let manifest_path = options
        .manifest
        .clone()
        .unwrap_or_else(|| paths.manifest_path.clone());
    let previous_manifest = if options.plan_only && manifest_path.exists() {
        Some(read_manifest(&manifest_path)?)
    } else {
        None
    };
    let config_path = options
        .config
        .clone()
        .unwrap_or_else(|| paths.config_path.clone());
    let config_rules = read_materialization_config_rules(&config_path)?;
    let mut include_patterns = config_rules.include_patterns;
    include_patterns.extend(options.include_patterns.clone());
    let mut exclude_patterns = config_rules.exclude_patterns;
    exclude_patterns.extend(options.exclude_patterns.clone());
    let ignore_patterns = read_codebase_graph_ignore(&source_root)?;
    let candidate_paths = candidates::select(&source_root, options)?;
    let staging_dir = paths.state_dir.join("native-staging");
    let artifact_root = paths.state_dir.join("artifacts");
    let spill_chunk_mib = options
        .spill_chunk_mib
        .or(config_rules.spill_chunk_mib)
        .unwrap_or(crate::api::context::DEFAULT_SPILL_CHUNK_MIB);
    let max_parallelism = options
        .max_parallelism
        .or(config_rules.max_parallelism)
        .unwrap_or(crate::api::context::DEFAULT_MAX_PARALLELISM);
    validate_execution_options(spill_chunk_mib, max_parallelism)?;

    Ok(NativeSyntaxMaterializationRequest {
        source_root: source_root.to_string_lossy().to_string(),
        repository_label: paths.repo_name,
        mode: options.mode.clone(),
        parser_version: "native-rust-cli-v1".to_string(),
        manifest_schema_version: MATERIALIZATION_MANIFEST_SCHEMA_VERSION,
        ontology: "code_ontology_v1".to_string(),
        ontology_schema: Default::default(),
        previous_manifest,
        profiles: Vec::new(),
        excluded_parts: default_excluded_parts(),
        include_patterns,
        exclude_patterns,
        ignore_patterns,
        candidate_paths,
        artifact_root: artifact_root.to_string_lossy().into_owned(),
        db_path: db_path.to_string_lossy().to_string(),
        include_fts: options.include_fts,
        schema_statements: Vec::new(),
        staging_dir: staging_dir.to_string_lossy().to_string(),
        atomic_rebuild: true,
        strict: true,
        parallel: options.parallel,
        spill_chunk_mib,
        max_parallelism,
        progress: options.progress,
    })
}

pub(crate) fn read_materialization_config_rules(path: &Path) -> Result<ConfigScanRules, String> {
    if !path.exists() {
        return Ok(ConfigScanRules::default());
    }
    let text = fs::read_to_string(path)
        .map_err(|error| format!("failed to read config {}: {error}", path.display()))?;
    let value: serde_json::Value = serde_json::from_str(&text)
        .map_err(|error| format!("failed to parse config {}: {error}", path.display()))?;
    let materialization = value
        .get("materialization")
        .and_then(serde_json::Value::as_object);
    Ok(ConfigScanRules {
        include_patterns: materialization
            .and_then(|payload| payload.get("include"))
            .map(json_string_array)
            .unwrap_or_default(),
        exclude_patterns: materialization
            .and_then(|payload| payload.get("exclude"))
            .map(json_string_array)
            .unwrap_or_default(),
        spill_chunk_mib: materialization
            .and_then(|payload| payload.get("spill_chunk_mib"))
            .and_then(serde_json::Value::as_u64),
        max_parallelism: materialization
            .and_then(|payload| payload.get("max_parallelism"))
            .and_then(serde_json::Value::as_u64)
            .and_then(|value| usize::try_from(value).ok()),
    })
}

fn validate_execution_options(spill_chunk_mib: u64, max_parallelism: usize) -> Result<(), String> {
    if spill_chunk_mib == 0 || max_parallelism == 0 {
        return Err("spill_chunk_mib and max_parallelism must be positive".into());
    }
    Ok(())
}

fn json_string_array(value: &serde_json::Value) -> Vec<String> {
    value
        .as_array()
        .map(|items| {
            items
                .iter()
                .filter_map(serde_json::Value::as_str)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}

pub(crate) fn read_codebase_graph_ignore(source_root: &Path) -> Result<Vec<String>, String> {
    let path = source_root.join(".codebaseGraphignore");
    if !path.exists() {
        return Ok(Vec::new());
    }
    let text = fs::read_to_string(&path)
        .map_err(|error| format!("failed to read {}: {error}", path.display()))?;
    Ok(text
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(str::to_string)
        .collect())
}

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
