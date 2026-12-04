use crate::profiles::ProfileSet;
use std::collections::BTreeSet;
use std::path::PathBuf;

#[derive(Debug)]
pub(in crate::api::refresh) struct WatchPaths {
    pub(in crate::api::refresh) source_root: PathBuf,
    pub(in crate::api::refresh) current_dir: PathBuf,
    pub(super) protected_roots: Vec<PathBuf>,
}

#[derive(Debug)]
pub(in crate::api::refresh) struct ConfigurationWatch {
    pub(super) files: [PathBuf; 2],
    pub(super) signatures: [Option<String>; 2],
    pub(super) ignore_path: PathBuf,
    pub(super) ignore_signature: Option<String>,
}

pub(in crate::api::refresh) fn is_config_path(path: &str) -> bool {
    path == ".codebaseGraph/config.json" || path.starts_with("@config:")
}

#[derive(Debug)]
pub(super) struct WatchRules {
    pub(super) excluded_parts: BTreeSet<String>,
    pub(super) include_patterns: Vec<String>,
    pub(super) exclude_patterns: Vec<String>,
    pub(super) ignore_patterns: Vec<String>,
    pub(super) profiles: ProfileSet,
}
