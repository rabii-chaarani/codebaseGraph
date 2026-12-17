//! Repository-local agent loop hooks.
//!
//! Hooks are deliberately advisory. They query the already managed loopback
//! MCP daemon, never open graph storage, and always return a successful hook
//! response when the daemon is unavailable.

use crate::api::context::{read_install_config, GraphInstallConfig};
use crate::api::MAX_HOOK_TIMEOUT;
use crate::mcp_client::McpLoopbackSession;
use crate::storage::atomic::{write_bytes_atomically, write_json_atomically};
use fs2::FileExt;
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};
use std::env;
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub(crate) const MANAGED_ID: &str = "codebase-graph-v1";
const MAX_STDIN_BYTES: usize = 1024 * 1024;
const MAX_PROMPT_BYTES: usize = 4096;
const MAX_CONTEXT_CHARS: usize = 6000;
const CACHE_MAX_AGE: Duration = Duration::from_secs(24 * 60 * 60);
const HOOK_DEADLINE: Duration = Duration::from_secs(3);
const CACHE_CLAIM_LOCK_NAME: &str = ".claim.lock";
static CACHE_CLAIM_SEQUENCE: AtomicU64 = AtomicU64::new(0);

mod client;
mod metadata;
mod names;
mod selection;
pub use client::AgentHookClient;
pub use metadata::hook_target_path;
use metadata::reload_instructions;
use names::event_names;
pub use selection::resolve_agent_hook_clients;
#[allow(dead_code)]
pub(crate) fn setup_config_path(repo_root: &Path) -> PathBuf {
    repo_root.join(".codebaseGraph/config.json")
}

pub(crate) fn repository_fingerprint(repo_root: &Path) -> String {
    let path = repo_root
        .canonicalize()
        .unwrap_or_else(|_| repo_root.to_path_buf());
    let digest = Sha256::digest(path.to_string_lossy().as_bytes());
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

mod cleanup;
mod commands;
mod managed;
mod merge;
mod shell;
use cleanup::remove_managed_from_event;
use managed::managed_command;
use merge::merge_hooks;

mod files;
mod ownership;
mod snapshot;
use files::{load_json, write_json};
use ownership::update_ownership;
use snapshot::{restore_file, snapshot_file};

mod change;
mod planning;
mod prune;
mod reconcile;
mod remove;
mod roots;
mod summary;
mod transaction;
use change::Change;
use prune::prune;
pub(crate) use reconcile::{reconcile_agent_hooks, reconcile_agent_hooks_with_command};
pub(crate) use remove::remove_agent_hooks;

mod verify;
pub(crate) use verify::verify_agent_hooks;

mod event;
mod inference;
mod input;
mod tool;
use event::{event_from_input, HookEvent};
use input::*;
use tool::{is_vscode_payload, relevant_tool};

mod cache;
mod claim;
mod health;
mod output;
mod purge;
use cache::*;
use claim::*;
use health::*;
use output::*;
use purge::purge_cache;

mod context;
mod lookup;
mod session;
mod workspace;
use context::run_graph_context;
use session::*;
use workspace::{config_root, validate_cwd};

mod delivery;
mod prompt;
mod runner;
mod stdin;
pub(crate) use runner::run_agent_hook;
#[cfg(test)]
use stdin::read_bounded_stdin;
pub(crate) use stdin::{run_agent_hook_json, run_agent_hook_stdin};
#[cfg(test)]
mod tests;
