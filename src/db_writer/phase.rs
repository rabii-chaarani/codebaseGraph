mod copy;
mod ddl;
mod output;
#[cfg(debug_assertions)]
mod quoted;
mod request_file;
#[cfg(debug_assertions)]
mod staged;
use super::{
    connect_ladybug_database, open_ladybug_database_with_threads, rss::sample_process_rss,
};
use crate::{
    error::NativeError,
    process_lifecycle::{self, OutputMode, PreparedChild, SpawnSpec},
};
use lbug::Connection;
use serde::{Deserialize, Serialize};
use std::{
    cell::RefCell,
    fs::{self, OpenOptions},
    io::{BufReader, BufWriter, Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{
        atomic::{AtomicU64, Ordering},
        OnceLock,
    },
};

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

struct PhaseParentScope(Option<crate::storage::run_workspace::ParentRunScope>);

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
    ArtIndex {
        table: String,
    },
    Index {
        table: String,
    },
    PostCopy {
        statement: String,
        runtime_loads: Vec<String>,
    },
}

mod run;
pub(super) use run::run_isolated_phase;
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

mod protocol;
use protocol::validate_phase_protocol;
mod file;
pub(crate) use file::execute_phase_file;
mod execute;
use execute::execute_phase;
mod query;
use super::statements::{copy_target, run_schema_query};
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
mod claim;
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

#[cfg(test)]
mod tests;

mod plain;

mod parent;

#[cfg(test)]
#[test]
fn workspace_scope_restores_previous_root() {
    let root = PathBuf::from("outer");
    scope::with_phase_workspace_root(root.clone(), || {
        scope::with_phase_workspace_root("inner".into(), || {});
        PHASE_WORKSPACE_ROOT.with(|slot| assert_eq!(slot.borrow().as_ref(), Some(&root)));
    });
}

#[cfg_attr(target_os = "macos", path = "phase/mac_command.rs")]
mod command;
#[cfg(target_os = "macos")]
mod label;
mod owner;
mod reservation;
pub(crate) use reservation::schema as with_reserved_schema;
mod scope;
mod settings;
use command::traced_phase_command;
use owner::cleanup_phase_files;
#[cfg(test)]
use scope::with_phase_workspace_root;
pub(crate) use scope::{phase_has_parent_workspace, with_phase_workspace_scope};
pub(super) use settings::phase_worker_available;
pub(crate) use settings::register_phase_worker_executable;

#[cfg(test)]
#[test]
fn phase_registration_never_reuses_existing_workspace() {
    let dir = std::env::temp_dir().join(format!("phase-claim-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let result = register::create(&dir, None).unwrap();
    assert!(result.is_none());
    fs::remove_dir(dir).unwrap();
}
