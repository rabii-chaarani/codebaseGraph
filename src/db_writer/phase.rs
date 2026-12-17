mod copy;
mod ddl;
mod output;
#[cfg(debug_assertions)]
mod quoted;
mod request_file;
#[cfg(debug_assertions)]
mod staged;
use super::rss::sample_process_rss;
use super::{connect_ladybug_database, open_ladybug_database_with_threads};
use crate::error::NativeError;
use crate::process_lifecycle::{self, OutputMode, PreparedChild, SpawnSpec};
use lbug::Connection;
use serde::{Deserialize, Serialize};
use std::cell::RefCell;
use std::fs::{self, OpenOptions};
use std::io::{BufReader, BufWriter, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::OnceLock;

const PHASE_PROTOCOL_VERSION: u64 = 2;
const MAX_CHILD_ERROR_BYTES: usize = 64 * 1024;
static PHASE_WORKER_EXECUTABLE: OnceLock<PathBuf> = OnceLock::new();
static PHASE_SEQUENCE: AtomicU64 = AtomicU64::new(0);

thread_local! {
    static PHASE_WORKSPACE_ROOT: RefCell<Option<PathBuf>> = const { RefCell::new(None) };
    static PHASE_PARENT_RUN: RefCell<Option<crate::storage::run_workspace::ParentRunScope>> = const { RefCell::new(None) };
}

// Synchronous API execution owns this scope. Keep it local to the calling
// thread, restore nested scopes, and restore on unwind as well as normal exit.
struct PhaseWorkspaceScope(Option<PathBuf>);

impl Drop for PhaseWorkspaceScope {
    fn drop(&mut self) {
        PHASE_WORKSPACE_ROOT.with(|slot| *slot.borrow_mut() = self.0.take());
    }
}

pub(crate) fn with_phase_workspace_root<T>(root: PathBuf, execute: impl FnOnce() -> T) -> T {
    let previous = PHASE_WORKSPACE_ROOT.with(|slot| slot.replace(Some(root)));
    let _scope = PhaseWorkspaceScope(previous);
    execute()
}

pub(crate) fn phase_has_parent_workspace() -> bool {
    PHASE_PARENT_RUN.with(|slot| slot.borrow().is_some())
}

struct PhaseParentScope(Option<crate::storage::run_workspace::ParentRunScope>);
impl Drop for PhaseParentScope {
    fn drop(&mut self) {
        PHASE_PARENT_RUN.with(|slot| *slot.borrow_mut() = self.0.take());
    }
}
pub(crate) fn with_phase_workspace_scope<T>(
    root: PathBuf,
    parent: Option<crate::storage::run_workspace::ParentRunScope>,
    execute: impl FnOnce() -> T,
) -> T {
    let previous = PHASE_PARENT_RUN.with(|slot| slot.replace(parent));
    let _parent = PhaseParentScope(previous);
    with_phase_workspace_root(root, execute)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(super) struct LadybugWritePhaseRequest {
    version: u64,
    db_path: PathBuf,
    max_num_threads: u64,
    phase: LadybugWritePhase,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(super) enum LadybugWritePhase {
    Schema {
        defer_hash_indexes: bool,
        statements: Vec<String>,
    },
    Copy {
        index: usize,
        total: usize,
        statement: String,
        runtime_loads: Vec<String>,
    },
    Index {
        table: String,
    },
    PostCopy {
        statement: String,
        runtime_loads: Vec<String>,
    },
}

impl LadybugWritePhaseRequest {
    pub(super) fn new(
        db_path: impl Into<PathBuf>,
        max_num_threads: u64,
        phase: LadybugWritePhase,
    ) -> Self {
        Self {
            version: PHASE_PROTOCOL_VERSION,
            db_path: db_path.into(),
            max_num_threads,
            phase,
        }
    }
}

pub(crate) fn register_phase_worker_executable(path: PathBuf) {
    let _ = PHASE_WORKER_EXECUTABLE.set(path);
}

pub(super) fn phase_worker_available() -> bool {
    PHASE_WORKER_EXECUTABLE.get().is_some()
}

pub(super) fn run_isolated_phase(request: &LadybugWritePhaseRequest) -> Result<u64, NativeError> {
    let _database_use =
        crate::storage::maintenance::lifecycle::ownership::DatabaseUseLease::acquire_shared(
            &request.db_path,
        )?;
    let executable = PHASE_WORKER_EXECUTABLE.get().ok_or_else(|| {
        NativeError::InvalidInput("Ladybug phase worker executable is not registered".to_string())
    })?;

    let request = binding::absolute(request)?;
    let inherited = process_lifecycle::inherited_containment().map_err(NativeError::Database)?;
    let registry_root = binding::registry(inherited)?;
    launch::run(&request, executable, inherited, registry_root)
}
mod binding;
mod inherited;
mod launch;
mod monitor;
mod stderr;
struct Paths<'a> {
    request: &'a Path,
    stderr: &'a Path,
    workspace: &'a Path,
}
mod guarded;
mod outcome;
mod teardown;
use guarded::run_guarded_phase;
struct PhaseWorkspaceOwner {
    registration: crate::storage::maintenance::lifecycle::controls::WorkspaceRegistration,
    owner: crate::storage::locks::LockedFile,
    mutation: crate::storage::maintenance::lifecycle::ownership::ReferenceMutation<'static>,
    _parent: crate::storage::run_workspace::ParentRunScope,
}
impl PhaseWorkspaceOwner {
    fn finish_if_empty(self) {
        let _ = self.registration.terminal(
            &self.owner,
            &self.mutation,
            crate::storage::maintenance::lifecycle::controls::WorkspaceDisposition::AbortedNotPublished,
        );
    }
}

fn cleanup_phase_files(request_path: &Path, stderr_path: &Path) {
    let _ = fs::remove_file(request_path);
    let _ = fs::remove_file(stderr_path);
}

fn traced_phase_command(
    executable: &Path,
    _request: &LadybugWritePhaseRequest,
    _request_path: &Path,
) -> Result<Command, NativeError> {
    #[cfg(target_os = "macos")]
    if let Some(trace_root) = std::env::var_os("CODEBASE_GRAPH_PHASE_TIMING_DIR") {
        let trace_root = PathBuf::from(trace_root);
        fs::create_dir_all(&trace_root)?;
        let request_name = _request_path
            .file_stem()
            .and_then(|name| name.to_str())
            .unwrap_or("ladybug-phase");
        let trace_path = trace_root.join(format!(
            "{}-{}.time",
            request_name,
            _request.phase.trace_label()
        ));
        let mut command = Command::new("/usr/bin/time");
        command.arg("-l").arg("-o").arg(trace_path).arg(executable);
        return Ok(command);
    }
    Ok(Command::new(executable))
}

mod protocol;
use protocol::validate_phase_protocol;
mod file;
pub(crate) use file::execute_phase_file;
mod execute;
use execute::execute_phase;
mod query;
use query::*;
#[cfg(debug_assertions)]
mod copy_source;
#[cfg(debug_assertions)]
mod escape;
#[cfg(debug_assertions)]
mod event;
#[cfg(debug_assertions)]
mod instance;
#[cfg(debug_assertions)]
mod trace;
#[cfg(debug_assertions)]
use copy_source::copy_source_metadata;
#[cfg(debug_assertions)]
use instance::test_process_instance;
#[cfg(debug_assertions)]
use trace::record_test_phase_result;

#[cfg(debug_assertions)]
mod allocation;
#[cfg(debug_assertions)]
mod barrier;
#[cfg(debug_assertions)]
mod trigger;
#[cfg(debug_assertions)]
use allocation::allocate_test_phase_memory;
#[cfg(debug_assertions)]
use barrier::wait_for_test_phase_barrier;
#[cfg(test)]
fn write_phase_request(
    request: &LadybugWritePhaseRequest,
    registry_root: Option<&Path>,
) -> Result<PathBuf, NativeError> {
    write_phase_request_owned(request, registry_root).map(|(path, _)| path)
}

struct Location {
    path: PathBuf,
    owner: Option<PhaseWorkspaceOwner>,
}
mod register;
mod request;
mod workspace;
use request::write_phase_request_owned;
mod diagnostic;
mod tail;
mod utf8;
use diagnostic::isolated_phase_error;
use tail::read_error_tail;
#[cfg(test)]
use tail::read_error_tail_from;
use utf8::{truncate_utf8_head, truncate_utf8_tail};
#[cfg(target_os = "macos")]
impl LadybugWritePhase {
    fn trace_label(&self) -> String {
        let label = match self {
            Self::Schema { .. } => "schema",
            Self::Copy { statement, .. } => copy_target(statement),
            Self::Index { table } => table,
            Self::PostCopy { .. } => "post-copy",
        };
        label
            .chars()
            .map(|character| {
                if character.is_ascii_alphanumeric() || character == '-' || character == '_' {
                    character
                } else {
                    '_'
                }
            })
            .collect()
    }
}

#[cfg(test)]
mod tests;
#[cfg(test)]
#[test]
fn utf8_truncation_does_not_split_codepoints() {
    assert_eq!(utf8::truncate_utf8_head("a水", 2), "a");
    assert_eq!(utf8::truncate_utf8_tail("水a", 2), "a");
}

#[cfg(all(test, debug_assertions))]
#[test]
fn copy_source_decodes_tab_escape() {
    assert_eq!(escape::unescape('t'), '\t');
}

#[cfg(all(test, debug_assertions))]
#[test]
fn allocation_rejects_oversized_values() {
    assert!(allocation::size("536870913").is_err());
}

#[cfg(test)]
#[test]
fn phase_protocol_rejects_next_version() {
    assert!(protocol::validate_phase_protocol(PHASE_PROTOCOL_VERSION + 1).is_err());
}

#[cfg(test)]
#[test]
fn plain_request_creation_refuses_existing_files() {
    let dir = std::env::temp_dir().join(format!(
        "cbg-writer-output-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&dir).unwrap();
    let path = dir.as_path().join("request");
    fs::write(&path, b"original").unwrap();
    let request = LadybugWritePhaseRequest::new(
        "db",
        1,
        LadybugWritePhase::Index {
            table: "File".into(),
        },
    );
    assert!(!output::create(&path, &request, false).unwrap());
    assert_eq!(fs::read(path).unwrap(), b"original");
    fs::remove_dir_all(dir).unwrap();
}
mod plain;

#[cfg(test)]
#[test]
fn local_request_path_includes_sequence() {
    let location = request::local(Path::new("root"), 42);
    assert!(location
        .path
        .ends_with(format!(".ladybug-phase-{}-42.json", std::process::id())));
    assert!(location.owner.is_none());
}

mod parent;

#[cfg(test)]
#[test]
fn bound_workspace_survives_cleanup() {
    let dir = std::env::temp_dir().join(format!(
        "cbg-writer-guard-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&dir).unwrap();
    let workspace = dir.as_path();
    let marker = workspace.join(".workspace.binding");
    fs::write(&marker, b"bound").unwrap();
    Paths {
        workspace,
        request: &workspace.join("request"),
        stderr: &workspace.join("stderr"),
    }
    .cleanup();
    assert!(marker.exists());
    fs::remove_dir_all(dir).unwrap();
}

#[cfg(test)]
#[test]
fn registry_workspace_uses_request_parent() {
    assert_eq!(
        launch::workspace_path(Path::new("root/request.json"), true),
        Path::new("root")
    );
}
