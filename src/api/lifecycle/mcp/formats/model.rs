use crate::api::lifecycle::mcp::types::McpServerDescriptor;

#[derive(Debug)]
pub(in crate::api::lifecycle) struct RenderedNativeConfig {
    pub(in crate::api::lifecycle) text: String,
    pub(in crate::api::lifecycle) action: String,
    pub(in crate::api::lifecycle) entry: serde_json::Value,
    pub(in crate::api::lifecycle) patch: serde_json::Value,
    pub(in crate::api::lifecycle) payload: serde_json::Value,
    pub(in crate::api::lifecycle) legacy_cleanup: serde_json::Value,
}

pub(in crate::api::lifecycle::mcp) struct RemovedNativeConfig {
    pub(in crate::api::lifecycle::mcp) text: String,
    pub(in crate::api::lifecycle::mcp) action: String,
    pub(in crate::api::lifecycle::mcp) previous: serde_json::Value,
    pub(in crate::api::lifecycle::mcp) payload: serde_json::Value,
}

pub(in crate::api::lifecycle::mcp) struct RenamedNativeConfig {
    pub(in crate::api::lifecycle::mcp) text: String,
    pub(in crate::api::lifecycle::mcp) action: String,
    pub(in crate::api::lifecycle::mcp) registration: Option<ManagedStdioEntry>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::api::lifecycle) struct ManagedStdioEntry {
    pub(in crate::api::lifecycle) command: String,
    pub(in crate::api::lifecycle) args: Vec<String>,
}

pub(in crate::api::lifecycle) fn descriptor_signature(
    descriptor: &McpServerDescriptor,
) -> ManagedStdioEntry {
    ManagedStdioEntry {
        command: descriptor.command.clone(),
        args: descriptor.args.clone(),
    }
}

impl RemovedNativeConfig {
    pub(super) fn absent(payload: serde_json::Value) -> Self {
        Self {
            text: String::new(),
            action: "unchanged".into(),
            previous: serde_json::Value::Null,
            payload,
        }
    }
}
