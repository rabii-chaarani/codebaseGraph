use crate::api::lifecycle::mcp::formats::hermes_syntax::{
    parse_hermes_endpoint_entries, parse_hermes_managed_entries, remove_marked_block,
    upsert_marked_block,
};
use crate::api::lifecycle::mcp::formats::model::{
    descriptor_signature, ManagedStdioEntry, RemovedNativeConfig, RenamedNativeConfig,
    RenderedNativeConfig,
};
use crate::api::lifecycle::mcp::types::{McpExistingEntryPolicy, McpServerDescriptor};
use serde_json::json;
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum ManagedHermesEndpoint {
    Stdio(ManagedStdioEntry),
    Http { url: String },
}

mod http;
mod policy;
mod result;
mod stdio;
mod yaml;
pub(super) use http::*;
pub(super) use stdio::*;
pub(super) use yaml::hermes_yaml_block_from_endpoint_entries;
pub(in crate::api::lifecycle) use yaml::hermes_yaml_block_from_entries;
#[cfg(test)]
pub(in crate::api::lifecycle) use yaml::yaml_scalar;
mod edit;
mod remove;
mod rename;
pub(super) use remove::*;
pub(super) use rename::*;
#[cfg(test)]
#[test]
fn removed_http_entry_preserves_url() {
    assert_eq!(
        edit::previous(Some(ManagedHermesEndpoint::Http {
            url: "example".into()
        })),
        json!({"url":"example"})
    );
}

#[cfg(test)]
#[test]
fn equal_block_stays_unchanged() {
    assert_eq!(
        policy::action(Some("a"), "b", Some("same"), "same\n"),
        "unchanged"
    );
}
