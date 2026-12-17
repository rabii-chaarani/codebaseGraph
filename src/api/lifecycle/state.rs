use crate::api::context::{resolve_runtime, RepoRuntime};
use crate::api::contracts::RepoSelector;
use crate::api::lifecycle::files::read_json_file;
use std::fs;
use std::path::{Path, PathBuf};

mod guard;
pub(crate) struct GraphStatePaths {
    pub(crate) repo_name: String,
    pub(crate) state_dir: PathBuf,
    pub(crate) db_path: PathBuf,
    pub(crate) manifest_path: PathBuf,
    pub(crate) config_path: PathBuf,
}

mod active;
mod cleanup;
mod derive;
mod install;
mod name;
mod remove;
pub(super) use active::*;
pub(super) use cleanup::*;
pub(super) use guard::*;
pub(super) use install::*;
pub(crate) use name::safe_name;
pub(super) fn canonical_or_self(path: &Path) -> PathBuf {
    path.canonicalize().unwrap_or_else(|_| path.to_path_buf())
}

#[cfg(test)]
#[test]
fn unsafe_name_falls_back_to_repository() {
    assert_eq!(name::safe_name("../--"), "repository");
    assert_eq!(name::safe_name("a b"), "a_b");
}
