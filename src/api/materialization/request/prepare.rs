use super::*;
use crate::protocol::NativeManifest;
pub(super) struct Inputs<'a> {
    options: &'a MaterializeOptions,
    paths: RepoPaths,
    source_root: std::path::PathBuf,
    db_path: std::path::PathBuf,
    previous_manifest: Option<NativeManifest>,
    rules: ConfigScanRules,
    ignore_patterns: Vec<String>,
    candidate_paths: Vec<String>,
    limits: (u64, usize),
}
mod configured;
mod finish;
mod load;
