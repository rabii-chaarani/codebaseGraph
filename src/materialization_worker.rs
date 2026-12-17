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
fn execute_isolated_worker(
    options: &MaterializeOptions,
    candidate_paths: Option<Vec<String>>,
    mut worker_pid: impl FnMut(Option<u32>),
    should_cancel: impl Fn() -> bool,
    wait_for_lock: bool,
    executable: &Path,
) -> Result<NativeSyntaxMaterializationResponse, String> {
    let _lease = reservation::reserve(options, wait_for_lock, &should_cancel)?;
    let mut job = setup::setup(options, candidate_paths, &should_cancel)?;
    let mut child = spawn::prepare(&mut job, executable)?;
    let Job {
        workspace,
        owner: worker_owner,
        state_path,
        before_publication,
        build_id,
    } = job;
    let result_path = workspace.join("result.json");
    let stderr_path = workspace.join("stderr.log");
    let descriptor = child.descriptor().clone();
    let pid = child.id();
    let mut progress = child.take_stdout().map(|stdout| {
        let progress_build_id = build_id.clone();
        thread::spawn(move || drain_progress(stdout, &progress_build_id))
    });
    // Persist the capability and native proof before allowing any build work.
    if let Err(error) = process_lifecycle::write_private_json(&state_path, &descriptor) {
        match child.terminate("state persistence failed") {
            Ok(outcome) if outcome.containment_empty => {
                join_progress(progress.take());
                finish_empty_worker_workspace(worker_owner, &workspace);
                return Err(format!("failed to record materialization worker state: {error}"));
            }
            _ => return Err(containment_unknown_error(format!(
                "failed to record materialization worker state and could not prove teardown: {error}"
            ))),
        }
    }
    let started = debug_worker_start_barrier(&should_cancel).and_then(|()| {
        if should_cancel() {
            child.terminate("cancel")
        } else {
            child.start().and_then(|()| {
                worker_pid(Some(pid));
                supervise_worker_process(&mut child, &should_cancel)
            })
        }
    });
    let supervision = match started {
        Ok(outcome) => outcome,
        Err(error) => {
            // A failed control exchange is ambiguous: retain evidence unless a
            // subsequent authenticated teardown proves the containment empty.
            match child.terminate("supervision failed") {
                Ok(outcome) if outcome.containment_empty => {
                    join_progress(progress.take());
                    finish_empty_worker_workspace(worker_owner, &workspace);
                    clear_worker_execution_state(
                        &state_path,
                        &descriptor.build_id,
                        &workspace,
                        &mut worker_pid,
                    );
                    return Err(format!(
                        "failed to supervise materialization worker: {error}"
                    ));
                }
                _ => {
                    worker_pid(None);
                    return Err(containment_unknown_error(error));
                }
            }
        }
    };
    worker_pid(None);
    if !supervision.containment_empty {
        return Err(containment_unknown_error(supervision.to_string()));
    }
    join_progress(progress);
    if supervision.cancelled {
        finish_empty_worker_workspace(worker_owner, &workspace);
        clear_worker_execution_state(
            &state_path,
            &descriptor.build_id,
            &workspace,
            &mut worker_pid,
        );
        return Err(materialization_cancelled_error());
    }
    let outcome = if result_path.exists() {
        read_worker_result(&result_path, &build_id).and_then(|result| result.outcome)
    } else if supervision.success {
        reconcile_completed_publication(options, before_publication, &build_id)
    } else {
        let error = bounded_child_error(&fs::read(&stderr_path).unwrap_or_default());
        Err(format!(
            "materialization worker exited with {supervision}: {error}"
        ))
    };
    let outcome = outcome.map(|mut response| {
        response.phase_high_water_marks.insert(
            "materialization_worker_rss".to_string(),
            supervision.high_water_bytes,
        );
        response
    });
    remove_worker_state(&state_path, &descriptor.build_id);
    finish_empty_worker_workspace(worker_owner, &workspace);
    outcome
}

/// Deterministic fault boundary after durable recovery state and before START.
/// The release binary deliberately ignores all test barrier configuration.
fn debug_worker_start_barrier(should_cancel: &impl Fn() -> bool) -> Result<(), String> {
    #[cfg(debug_assertions)]
    if let Some(directory) = std::env::var_os("CODEBASE_GRAPH_TEST_WORKER_START_BARRIER_DIR") {
        let directory = PathBuf::from(directory);
        fs::create_dir_all(&directory)
            .map_err(|error| format!("failed to create worker START barrier: {error}"))?;
        write_json_atomically(
            &directory.join("state-persisted.json"),
            &serde_json::json!({"owner_pid": std::process::id()}),
        )
        .map_err(|error| format!("failed to publish worker START barrier: {error}"))?;
        let deadline = std::time::Instant::now() + Duration::from_secs(30);
        loop {
            if should_cancel() || directory.join("CONTINUE").is_file() {
                return Ok(());
            }
            if std::time::Instant::now() >= deadline {
                return Err("materialization worker START barrier timed out".into());
            }
            thread::sleep(SUPERVISOR_CHECK_INTERVAL);
        }
    }
    let _ = should_cancel;
    Ok(())
}

fn materialization_cancelled_error() -> String {
    MATERIALIZATION_CANCELLED_ERROR.to_string()
}

fn containment_unknown_error(reason: impl ToString) -> String {
    serde_json::json!({"error": "containment_unknown", "message": reason.to_string()}).to_string()
}

fn supervise_worker_process(
    child: &mut PreparedChild,
    should_cancel: &impl Fn() -> bool,
) -> Result<ExitOutcome, String> {
    loop {
        if should_cancel() {
            return child.terminate("cancel");
        }
        if let Some(outcome) = child.try_wait()? {
            return Ok(outcome);
        }
        thread::sleep(SUPERVISOR_CHECK_INTERVAL);
    }
}

fn join_progress(progress: Option<thread::JoinHandle<ProgressDrainStats>>) {
    if let Some(progress) = progress {
        let _ = progress.join();
    }
}

fn clear_worker_execution_state(
    state_path: &Path,
    build_id: &str,
    workspace: &Path,
    worker_pid: &mut impl FnMut(Option<u32>),
) {
    worker_pid(None);
    remove_worker_state(state_path, build_id);
    cleanup_worker_workspace(workspace);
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
