use crate::api::lifecycle::mcp::formats::model::{
    descriptor_signature, ManagedStdioEntry, RemovedNativeConfig, RenamedNativeConfig,
    RenderedNativeConfig,
};
use crate::api::lifecycle::mcp::types::{McpExistingEntryPolicy, McpServerDescriptor};
use serde_json::json;

pub(super) fn parse_toml_http_url(block: &str) -> Option<String> {
    block.lines().find_map(|line| {
        line.trim()
            .strip_prefix("url = ")
            .and_then(|value| serde_json::from_str::<String>(value).ok())
    })
}

mod policy;
mod result;
mod stdio;
pub(super) use stdio::*;
mod remove;
mod rename;
pub(super) use remove::*;
pub(super) use rename::*;
mod edit;
mod encode;
mod entry;
mod section;
pub(super) use edit::*;
pub(in crate::api::lifecycle) use encode::codex_toml_block;
pub(in crate::api::lifecycle) use entry::parse_toml_stdio_entry;
use entry::toml_stdio_matches;

#[cfg(test)]
#[test]
fn sections_include_environment() {
    let lines = ["[mcp_servers.a]", "[mcp_servers.a.env]", "[mcp_servers.b]"];
    assert_eq!(section::bounds(&lines, "a"), Some((0, 2)));
}

#[cfg(test)]
#[test]
fn rename_updates_both_headers() {
    assert_eq!(
        rename::headers("[mcp_servers.a]\n[mcp_servers.a.env]", "a", "b"),
        "[mcp_servers.b]\n[mcp_servers.b.env]"
    );
}

#[cfg(test)]
#[test]
fn matching_previous_patch_stays_unchanged() {
    assert_eq!(
        policy::action(None, "new", Some("block"), "block\n"),
        "unchanged"
    );
}

#[cfg(test)]
#[test]
fn codex_multiline_args_ignore_environment_fields() {
    let block = r#"[mcp_servers.graph]
command = "trusted"
args = [
  "mcp",
  "start", # preserve comment
]
[mcp_servers.graph.env]
command = "unrelated"
"#;
    let parsed = parse_toml_stdio_entry(block).unwrap();
    assert_eq!(parsed.command, "trusted");
    assert_eq!(parsed.args, ["mcp", "start"]);
}
