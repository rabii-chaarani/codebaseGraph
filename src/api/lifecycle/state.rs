use crate::api::context::{resolve_runtime, RepoRuntime};
use crate::api::contracts::RepoSelector;
use crate::api::lifecycle::files::read_json_file;
use std::fs;
use std::path::{Path, PathBuf};

mod guard;
pub(crate) use crate::api::context::RepoPaths as GraphStatePaths;

mod active;
mod cleanup;
mod install;
mod remove;
pub(crate) use crate::file_names::safe_name;
pub(super) use active::*;
pub(super) use cleanup::*;
pub(super) use guard::*;
pub(super) use install::*;
pub(super) fn canonical_or_self(path: &Path) -> PathBuf {
    path.canonicalize().unwrap_or_else(|_| path.to_path_buf())
}

#[cfg(test)]
#[test]
fn unsafe_name_falls_back_to_repository() {
    assert_eq!(safe_name("../--"), "repository");
    assert_eq!(safe_name("a b"), "a_b");
}
