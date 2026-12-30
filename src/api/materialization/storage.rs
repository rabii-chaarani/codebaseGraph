use super::manifest::read_manifest;
use super::options::{MaterializationIntent, MaterializeOptions};
use super::report::{append_cleanup_error, append_cleanup_errors};
use crate::protocol::NativeManifest;
use crate::storage::direct::{DirectStore, DirectWriteSession};
use crate::storage::layout::{
    direct::DirectLayout, sidecars::DIRECT_DB_SIDECAR_SUFFIXES, RepositoryLayout,
};
use crate::storage::managed::{GraphStorage, ManagedStore, ManagedWriteSession, StorageMode};
use crate::storage::run_workspace::{RunPhase, RunWorkspace};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug)]
pub(super) enum StorageExecution {
    Direct {
        db_path: PathBuf,
        manifest_path: PathBuf,
        artifact_root: PathBuf,
        session: DirectWriteSession,
        workspace: RunWorkspace,
        previous_manifest: Option<NativeManifest>,
    },
    Managed {
        artifact_root: PathBuf,
        session: ManagedWriteSession,
        previous_manifest: Option<NativeManifest>,
        store: ManagedStore,
    },
}

mod base;
mod paths;
mod phase;
mod status;
#[cfg(test)]
pub(super) use paths::run_root_from_candidate;
mod direct;
mod managed;
mod target;
mod workspace;
pub(super) use target::prepare_storage_execution;
mod candidate;
use candidate::cleanup_direct_candidate;
mod cancel;
mod discard;
mod remove;

#[cfg(test)]
mod tests;

#[cfg(test)]
mod checkpoint_tests;
