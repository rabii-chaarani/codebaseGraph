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
pub(crate) fn run_agent_hook(client: AgentHookClient, config_path: &Path, input: &Value) -> Value {
    if client == AgentHookClient::GithubCopilot && env::var_os("COPILOT_AGENT_PROMPT").is_some() {
        return json!({});
    }
    let event = event_from_input(input);
    let config_path = config_path.to_path_buf();
    let config = read_install_config(&config_path);
    let root = config
        .as_ref()
        .ok()
        .and_then(|config| config_root(&config_path, config).ok());
    if let Some(root) = root.as_deref() {
        purge_cache(root);
    }
    match event {
        HookEvent::SessionStart | HookEvent::SubagentStart => {
            match run_graph_context(input, &config_path) {
                Ok(context) => hook_output(client, event, context),
                Err(error) => hook_fallback(client, event, error),
            }
        }
        HookEvent::UserPromptSubmit => {
            let prompt = prompt_from_input(input);
            if prompt.is_empty() {
                return json!({});
            }
            match run_graph_context(input, &config_path) {
                Ok(context) => {
                    if client == AgentHookClient::GithubCopilot {
                        if let Some(root) = root.as_deref() {
                            write_cache(root, &input_session_id(input, &prompt), &prompt, &context);
                        }
                    }
                    hook_output(client, event, context)
                }
                Err(error) => hook_fallback(client, event, error),
            }
        }
        HookEvent::PreToolUse | HookEvent::PostToolUse
            if client == AgentHookClient::GithubCopilot =>
        {
            if event == HookEvent::PreToolUse
                && (!is_vscode_payload(input) || !relevant_tool(input))
            {
                return json!({});
            }
            if event == HookEvent::PostToolUse && is_vscode_payload(input) {
                return json!({});
            }
            let Some(root) = root.as_deref() else {
                return json!({});
            };
            let session = input_session_id(input, "");
            take_cached_context(root, &session)
                .map(|context| {
                    if is_vscode_payload(input) {
                        json!({
                            "hookSpecificOutput": {
                                "hookEventName": "PreToolUse",
                                "additionalContext": context,
                            },
                            "advisory": true,
                        })
                    } else {
                        json!({"additionalContext": context, "advisory": true})
                    }
                })
                .unwrap_or_else(|| json!({}))
        }
        _ => json!({}),
    }
}

pub(crate) fn read_bounded_stdin<R: Read>(reader: &mut R) -> Result<String, String> {
    let mut bytes = Vec::new();
    reader
        .take((MAX_STDIN_BYTES + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|error| error.to_string())?;
    if bytes.len() > MAX_STDIN_BYTES {
        return Err("agent hook input exceeded the 1 MiB bound".to_string());
    }
    String::from_utf8(bytes).map_err(|error| format!("agent hook input was not UTF-8: {error}"))
}

pub(crate) fn run_agent_hook_json(
    client: AgentHookClient,
    config_path: &Path,
    input: &str,
) -> Value {
    let parsed = match serde_json::from_str::<Value>(input) {
        Ok(value) => value,
        Err(error) => {
            return hook_fallback(
                client,
                HookEvent::UserPromptSubmit,
                format!("malformed hook input: {error}"),
            )
        }
    };
    run_agent_hook(client, config_path, &parsed)
}

pub(crate) fn run_agent_hook_stdin<W: Write>(
    client: AgentHookClient,
    config_path: &Path,
    stdin: &mut impl Read,
    stdout: &mut W,
) -> Result<(), String> {
    let input = match read_bounded_stdin(stdin) {
        Ok(input) => input,
        Err(error) => {
            serde_json::to_writer(
                &mut *stdout,
                &hook_fallback(client, HookEvent::UserPromptSubmit, error),
            )
            .map_err(|e| e.to_string())?;
            writeln!(stdout).map_err(|e| e.to_string())?;
            return Ok(());
        }
    };
    serde_json::to_writer(
        &mut *stdout,
        &run_agent_hook_json(client, config_path, &input),
    )
    .map_err(|error| error.to_string())?;
    writeln!(stdout).map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests;
