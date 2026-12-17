mod migration;
use crate::api::lifecycle::mcp::formats::model::{
    descriptor_signature, ManagedStdioEntry, RemovedNativeConfig, RenamedNativeConfig,
    RenderedNativeConfig,
};
use crate::api::lifecycle::mcp::types::{McpExistingEntryPolicy, McpServerDescriptor};
use migration::validate;
use serde_json::json;
use std::collections::BTreeMap;

mod destination;
mod endpoint;
mod http;
use endpoint::*;
pub(super) use http::render_json_http_config;
mod policy;
mod stdio;
pub(super) use stdio::render_json_config;
pub(super) fn json_adapter_root_path(adapter: &str) -> Vec<&'static str> {
    match adapter {
        "github-copilot" => vec!["servers"],
        "openclaw" => vec!["mcp", "servers"],
        _ => vec!["mcpServers"],
    }
}

mod container;
mod entry;
mod lookup;
mod object;
mod remove;
mod rename;
pub(super) use container::*;
use entry::json_stdio_matches;
pub(super) use entry::parse_json_stdio_entry;
pub(super) use lookup::*;
pub(super) use remove::*;
pub(super) use rename::*;
#[cfg(test)]
#[test]
fn json_loader_preserves_unknown_fields() {
    assert_eq!(object::load(Some("  ")).unwrap(), json!({}));
    assert_eq!(
        object::load(Some(r#"{"extra":1}"#)).unwrap(),
        json!({"extra":1})
    );
    assert!(object::load(Some("[]")).is_err());
}

#[cfg(test)]
#[test]
fn http_entry_tracks_client_conventions() {
    let h = BTreeMap::new();
    assert_eq!(
        endpoint::http_json_entry("lmstudio", "url", &h),
        json!({"url":"url"})
    );
    assert_eq!(
        endpoint::http_json_entry("openclaw", "url", &h)["transport"],
        "streamable-http"
    );
}

#[cfg(test)]
#[test]
fn json_action_distinguishes_existing_file() {
    assert_eq!(policy::action_for_json(None, &json!({}), true), "updated");
    assert_eq!(policy::action_for_json(None, &json!({}), false), "created");
}
