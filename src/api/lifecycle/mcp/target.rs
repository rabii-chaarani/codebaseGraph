use crate::api::lifecycle::mcp::metadata::manual_metadata_client;
use crate::api::lifecycle::mcp::types::{
    McpHarnessCapabilities, McpServerDescriptor, McpTargetLocality, ResolvedMcpTarget,
};
use std::env;
use std::path::{Component, Path, PathBuf};

pub fn mcp_harness_capabilities(client: &str, scope: &str) -> McpHarnessCapabilities {
    let adapter = adapter_id(client, scope);
    if manual_metadata_client(adapter) {
        McpHarnessCapabilities {
            stdio: false,
            loopback_streamable_http: false,
            manual_remote_https: true,
        }
    } else if adapter == "claude-desktop" {
        McpHarnessCapabilities {
            stdio: true,
            loopback_streamable_http: false,
            manual_remote_https: false,
        }
    } else {
        McpHarnessCapabilities {
            stdio: true,
            loopback_streamable_http: true,
            manual_remote_https: false,
        }
    }
}

mod resolve;
pub use resolve::resolve_mcp_target;
mod locality;
mod validate;
use locality::resolve_target_locality;
mod absolute;
use absolute::*;
mod components;
use components::*;
mod expand;
pub(crate) use expand::expand_path;
pub fn supported_mcp_clients() -> &'static [&'static str] {
    &[
        "claude",
        "claude-project",
        "codex",
        "copilot-studio",
        "generic",
        "github-copilot",
        "hermes",
        "lmstudio",
        "microsoft-copilot",
        "openclaw",
    ]
}

pub(super) fn install_scope(client: &str, scope: &str) -> String {
    if client == "claude-project" {
        "project".to_string()
    } else {
        scope.to_string()
    }
}

pub(super) fn adapter_id<'a>(client: &'a str, scope: &str) -> &'a str {
    if client == "claude" && scope == "project" {
        "claude-project"
    } else {
        client
    }
}

#[cfg(test)]
#[test]
fn scope_normalizes_before_locality() {
    assert_eq!(
        validate::request(" Claude-Project ", " USER ").unwrap(),
        ("claude-project".into(), "project".into())
    );
    assert_eq!(
        locality::default_for("codex", "user"),
        McpTargetLocality::Shared
    );
}
