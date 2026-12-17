use std::{
    collections::BTreeSet,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::{Duration, Instant},
};

use codebase_graph::api::{
    inspect_mcp_server, install_mcp_server, remove_mcp_server, rename_mcp_server,
    resolve_mcp_target, McpClientInstallOptions, McpClientRemovalOptions, McpClientRenameOptions,
    McpExistingEntryPolicy, McpInstallMode, McpServerDescriptor, McpTargetLocality,
    ResolvedMcpTarget,
};
use serde_json::json;
use sha2::{Digest, Sha256};

use crate::{
    authoring::{
        write_atomically, AuthoringConfig, AuthoringService, ConformanceAuthoringValidator,
        CreateBundleRequest, NoopRefreshNotifier, RepositoryRoot,
    },
    projection::ProjectionStore,
};

const DEFAULT_BUNDLE_ID: &str = "knowledge";
const DEFAULT_BUNDLE_PATH: &str = "knowledge";
const DEFAULT_MEMORY_INDEX_PATH: &str = "memory/index.md";
const DEFAULT_MEMORY_INDEX_CONTENT: &str = "# Agent Memory\n\nRepository-scoped durable agent memory is stored here.\n\nRecords are organized under `semantic/`, `episodic/`, and `procedural/`.\n";
const DEFAULT_MEMORY_SECTIONS: [(&str, &str); 3] = [
    (
        "semantic",
        "# Semantic Memory\n\nStable repository facts, terminology, invariants, contracts, ownership boundaries, and durable decisions are stored here.\n",
    ),
    (
        "episodic",
        "# Episodic Memory\n\nDistilled outcomes from repository work, including root causes, failed approaches, diagnostic discoveries, and reusable lessons, are stored here.\n",
    ),
    (
        "procedural",
        "# Procedural Memory\n\nVerified runbooks, workflows, repeatable operations, workarounds, and operating constraints are stored here.\n",
    ),
];
const DEFAULT_SERVER_NAME: &str = "k_wiki";
const INSTRUCTION_START: &str = "<!-- k-wiki:start -->";
const INSTRUCTION_END: &str = "<!-- k-wiki:end -->";
const MEMORY_INSTRUCTION_START: &str = "<!-- agent-memory:start -->";
const MEMORY_INSTRUCTION_END: &str = "<!-- agent-memory:end -->";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InstallOutcome {
    Initialized {
        state_root: PathBuf,
        bundle_root: PathBuf,
    },
    AlreadyInitialized {
        state_root: PathBuf,
        bundle_root: PathBuf,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct McpInstallRequest {
    pub client: String,
    pub scope: String,
    pub name: Option<String>,
    pub client_config_path: Option<PathBuf>,
    pub repo_root: Option<PathBuf>,
    pub dry_run: bool,
    pub verify: bool,
}

mod bundle;
mod directory;
mod instructions;
mod memory;
mod repository;
mod section;
use instructions::{install_instruction_blocks, install_instruction_blocks_with_servers};
pub use repository::install_repository;

mod clients;
mod registration;
pub use clients::install_mcp_client;
mod outcome;
mod verification;
pub use outcome::{has_partial_migration_failure, has_verification_failure};
use verification::attach_install_verification;
mod legacy;
mod naming;
use legacy::{apply_legacy_migration, merge_legacy_migration_result, plan_legacy_migration};
use naming::resolve_server_name;
fn build_descriptor(
    name: String,
    bundle_root: &Path,
    repository_root: &Path,
) -> McpServerDescriptor {
    McpServerDescriptor {
        name,
        command: std::env::var("K_WIKI_SERVER_COMMAND").unwrap_or_else(|_| "k-wiki".to_string()),
        args: vec!["mcp".to_string(), bundle_root.to_string_lossy().to_string()],
        repo_root: repository_root.to_path_buf(),
        timeout: 60,
        setup_config_path: None,
        tool_policy: Some("knowledge_wiki".to_string()),
        manual_http_metadata: None,
    }
}

mod root;
#[cfg(test)]
mod tests;
