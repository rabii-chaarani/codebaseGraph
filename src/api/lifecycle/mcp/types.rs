use crate::api::contracts::McpTransport;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::BTreeMap;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct McpServerDescriptor {
    pub name: String,
    pub command: String,
    pub args: Vec<String>,
    pub repo_root: PathBuf,
    pub timeout: u64,
    pub setup_config_path: Option<PathBuf>,
    pub tool_policy: Option<String>,
    pub manual_http_metadata: Option<serde_json::Value>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "transport", rename_all = "snake_case")]
pub enum McpEndpointDescriptor {
    Stdio {
        command: String,
        args: Vec<String>,
        #[serde(default)]
        env: BTreeMap<String, String>,
    },
    StreamableHttp {
        url: String,
        #[serde(default)]
        headers: BTreeMap<String, String>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct McpHarnessCapabilities {
    pub stdio: bool,
    pub loopback_streamable_http: bool,
    pub manual_remote_https: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum McpTargetLocality {
    RepositoryLocal,
    Shared,
    Manual,
}

impl McpTargetLocality {
    pub(super) fn as_str(self) -> &'static str {
        match self {
            Self::RepositoryLocal => "repository_local",
            Self::Shared => "shared",
            Self::Manual => "manual",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpInstallMode {
    Auto,
    FileAdapter,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpExistingEntryPolicy {
    Replace,
    RejectDifferent,
}

impl McpServerDescriptor {
    pub fn as_json(&self) -> serde_json::Value {
        json!({
            "name": &self.name,
            "transport": "stdio",
            "command": &self.command,
            "args": &self.args,
            "env": {},
            "cwd": serde_json::Value::Null,
            "setup_config_path": self.setup_config_path.as_ref().map(|path| path.to_string_lossy().to_string()),
            "repo_root": self.repo_root.to_string_lossy(),
            "timeout": self.timeout,
            "tool_policy": self.tool_policy,
        })
    }

    pub fn stdio_entry(&self, include_type: bool, include_timeout: bool) -> serde_json::Value {
        let mut entry = serde_json::Map::new();
        entry.insert("command".to_string(), json!(self.command));
        entry.insert("args".to_string(), json!(self.args));
        if include_type {
            entry.insert("type".to_string(), json!("stdio"));
        }
        if include_timeout {
            entry.insert("startup_timeout_sec".to_string(), json!(self.timeout));
        }
        serde_json::Value::Object(entry)
    }

    pub fn endpoint(&self, transport: McpTransport) -> Result<McpEndpointDescriptor, String> {
        match transport.resolved() {
            McpTransport::Stdio => Ok(McpEndpointDescriptor::Stdio {
                command: self.command.clone(),
                args: self.args.clone(),
                env: BTreeMap::new(),
            }),
            McpTransport::HttpDaemon => {
                let url = self
                    .manual_http_metadata
                    .as_ref()
                    .and_then(|metadata| metadata.get("url"))
                    .and_then(serde_json::Value::as_str)
                    .filter(|url| !url.trim().is_empty())
                    .ok_or_else(|| {
                        "setup config does not define a managed MCP HTTP endpoint".to_string()
                    })?;
                Ok(McpEndpointDescriptor::StreamableHttp {
                    url: url.to_string(),
                    headers: BTreeMap::new(),
                })
            }
            McpTransport::Auto => unreachable!("MCP transport was resolved"),
        }
    }
}

#[derive(Debug, Clone)]
pub struct McpClientInstallOptions {
    pub client: String,
    pub scope: String,
    pub client_config_path: Option<PathBuf>,
    pub dry_run: bool,
    pub install_method: McpInstallMode,
    pub existing_entry_policy: McpExistingEntryPolicy,
    pub legacy_server_names: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct ResolvedMcpTarget {
    pub client: String,
    pub scope: String,
    pub locality: McpTargetLocality,
    pub path: Option<PathBuf>,
}

#[derive(Debug, Clone)]
pub struct McpClientRemovalOptions {
    pub target: ResolvedMcpTarget,
    pub dry_run: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct McpServerRegistration {
    pub command: String,
    pub args: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(default)]
    pub transport: String,
}

#[derive(Debug, Clone)]
pub struct McpClientRenameOptions {
    pub target: ResolvedMcpTarget,
    pub dry_run: bool,
}
