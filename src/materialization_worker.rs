use crate::api::context::{resolve_runtime, RepoRuntime};
use crate::api::{
    execute_candidate_materialization, execute_materialization, read_manifest, MaterializeOptions,
    RepoSelector,
};
use crate::hash::sha256_file;
use crate::process_lifecycle::{
    self, BuildDescriptorV2, ExitOutcome, OutputMode, PreparedChild, RecoveryOutcome, SpawnSpec,
};
use crate::protocol::{
    GraphSummary, ManifestDiff, NativeSyntaxMaterializationResponse, ProgressEvent,
};
#[cfg(any(debug_assertions, test))]
use crate::storage::atomic::write_json_atomically;
use crate::storage::layout::{direct::DirectLayout, managed::ManagedLayout, managed_generation_id};
use crate::storage::locks::{try_open_locked, LockMode, WorkerLease};
use crate::storage::maintenance::lifecycle::controls::{
    WorkspaceDisposition, WorkspaceRegistration,
};
use crate::storage::maintenance::lifecycle::ownership::{ReferenceDomain, ReferenceMutation};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
#[cfg(test)]
use std::fs::OpenOptions;
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::OnceLock;
use std::thread;
use std::time::Duration;

const WORKER_PROTOCOL_VERSION: u64 = 2;
const WORKER_STATE_VERSION: u64 = 2;
const MAX_PROGRESS_FRAME_BYTES: usize = 64 * 1024;
const MAX_CHILD_ERROR_BYTES: usize = 64 * 1024;
const SUPERVISOR_CHECK_INTERVAL: Duration = Duration::from_millis(50);
const MATERIALIZATION_CANCELLED_ERROR: &str = r#"{"error":"materialization_cancelled"}"#;
static WORKER_EXECUTABLE: OnceLock<PathBuf> = OnceLock::new();
static WORKER_SEQUENCE: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Deserialize, Serialize)]
struct MaterializationWorkerRequest {
    version: u64,
    build_id: String,
    options: MaterializeOptions,
    candidate_paths: Option<Vec<String>>,
}

#[derive(Debug, Deserialize, Serialize)]
struct MaterializationWorkerResult {
    version: u64,
    build_id: String,
    outcome: Result<NativeSyntaxMaterializationResponse, String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct WorkerProgressFrame {
    version: u64,
    build_id: String,
    phase: String,
    current: usize,
    total: usize,
    path: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
struct WorkerState {
    version: u64,
    build_id: String,
    worker_pid: u32,
}

pub(crate) fn register_worker_executable(path: PathBuf) {
    let _ = WORKER_EXECUTABLE.set(path);
}

pub(crate) fn execute_refresh_worker_cancellable(
    options: &MaterializeOptions,
    candidate_paths: Vec<String>,
    worker_pid: impl FnMut(Option<u32>),
    should_cancel: impl Fn() -> bool,
) -> Result<NativeSyntaxMaterializationResponse, String> {
    execute_worker(
        options,
        Some(candidate_paths),
        worker_pid,
        should_cancel,
        true,
    )
}

pub(crate) fn execute_explicit_worker(
    options: &MaterializeOptions,
    worker_pid: impl FnMut(Option<u32>),
) -> Result<NativeSyntaxMaterializationResponse, String> {
    execute_worker(options, None, worker_pid, || false, false)
}

fn execute_worker(
    options: &MaterializeOptions,
    candidate_paths: Option<Vec<String>>,
    worker_pid: impl FnMut(Option<u32>),
    should_cancel: impl Fn() -> bool,
    wait_for_lock: bool,
) -> Result<NativeSyntaxMaterializationResponse, String> {
    if should_cancel() {
        return Err(materialization_cancelled_error());
    }
    let Some(executable) = WORKER_EXECUTABLE.get() else {
        // The in-process fallback has no child supervisor and therefore cannot
        // interrupt synchronous materialization after dispatch. The pre-dispatch
        // cancellation check above is the strongest guarantee available here;
        // production MCP refreshes register an isolated worker executable.
        return match candidate_paths {
            Some(candidate_paths) => execute_candidate_materialization(options, candidate_paths),
            None => execute_materialization(options),
        }
        .map(|(_, response)| response);
    };
    execute_isolated_worker(
        options,
        candidate_paths,
        worker_pid,
        should_cancel,
        wait_for_lock,
        executable,
    )
}

mod job;
mod reservation;
mod setup;
mod spawn;
use job::Job;

mod active;
mod barrier;
mod isolated;
mod outcome;
mod persist;
mod supervisor;
mod teardown;
use active::Active;
use barrier::debug_worker_start_barrier;
use isolated::execute_isolated_worker;
use teardown::{clear_worker_execution_state, join_progress};
fn materialization_cancelled_error() -> String {
    MATERIALIZATION_CANCELLED_ERROR.to_string()
}

fn containment_unknown_error(reason: impl ToString) -> String {
    serde_json::json!({"error": "containment_unknown", "message": reason.to_string()}).to_string()
}

mod execute;
mod request;
pub(crate) use execute::execute_worker_file;

mod containment;
mod controls;
mod lease;
mod lock;
mod state;
use lock::acquire_worker_lease;
mod recovery;
mod retire;
use controls::*;
use lease::*;
use recovery::recover_orphan_worker;

mod directory;
mod owner;
mod paths;
mod records;
mod workspace;
use owner::{finish_empty_worker_workspace, WorkerWorkspaceOwner};
use paths::worker_workspace_root;
use records::*;
use workspace::create_worker_workspace;
#[derive(Debug, Default, PartialEq, Eq)]
struct ProgressDrainStats {
    valid_frames: usize,
    oversized_frames: usize,
}

mod frame;
mod progress;
use progress::*;
mod materialize;

mod runtime;
use runtime::reconcile_runtime;
mod cleanup;
mod marker;
mod publication;
use cleanup::{bounded_child_error, cleanup_worker_workspace};
use marker::{publication_marker, publication_marker_from_runtime};
use publication::reconcile_completed_publication;
#[cfg(test)]
mod tests;
