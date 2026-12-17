mod adapter;
mod stale;
use crate::api::lifecycle::files::{read_json_file, snapshot_file};
use crate::api::lifecycle::mcp::descriptor::build_mcp_descriptor;
use crate::api::lifecycle::state::GraphStatePaths;
use crate::api::lifecycle::LifecycleOptions;
use crate::storage::atomic::write_json_atomically;
use serde_json::json;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

mod install;
mod preview;
mod replace;
pub(super) use install::reconcile_agent_hooks_for_mcp_install;
pub(super) use replace::reconcile_agent_hooks_for_lifecycle;
mod persist;
mod selection;
pub(super) use persist::*;
mod recorded;
use recorded::configured_agent_hook_clients;
mod uninstall;
pub(super) use uninstall::remove_all_agent_hooks_for_uninstall;
mod snapshot;
pub(super) use snapshot::*;
mod preserve;
pub(super) use preserve::*;

#[cfg(test)]
#[test]
fn project_alias_is_automatic_only() {
    assert_eq!(selection::installed("auto", "claude-project"), ["claude"]);
    assert!(selection::installed("claude-project", "claude").is_empty());
}

#[cfg(test)]
#[test]
fn disabled_hooks_preserve_existing_clients() {
    let value = preview::disabled();
    assert_eq!(value["reason"], "disabled");
    assert_eq!(value["action"], "skipped");
}
