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
pub fn install_mcp_client(request: McpInstallRequest) -> Result<serde_json::Value, String> {
    let repository_root = request
        .repo_root
        .clone()
        .unwrap_or_else(|| PathBuf::from("."))
        .canonicalize()
        .map_err(|_| "the repository root could not be located".to_string())?;
    if !repository_root.is_dir() {
        return Err("the repository root is not a directory".to_string());
    }

    let bundle_root = repository_root.join(DEFAULT_BUNDLE_PATH);
    if !bundle_root.is_dir() || !bundle_root.join("index.md").is_file() {
        return Err(
            "the repository does not contain knowledge/index.md; run k-wiki install first"
                .to_string(),
        );
    }
    let bundle_root = bundle_root
        .canonicalize()
        .map_err(|_| "the repository knowledge bundle could not be located".to_string())?;
    if !bundle_root.starts_with(&repository_root) {
        return Err(
            "the repository knowledge bundle must remain within the repository root".to_string(),
        );
    }

    let requested_client = request.client.trim().to_ascii_lowercase();
    let clients = if requested_client == "all" {
        codebase_graph::api::supported_mcp_clients()
            .iter()
            .copied()
            .map(str::to_string)
            .collect::<Vec<_>>()
    } else {
        vec![request.client.trim().to_string()]
    };
    let mut results = Vec::new();
    let mut instruction_names = BTreeSet::new();
    for client in clients {
        match install_single_mcp_client(&repository_root, &bundle_root, &request, client.clone()) {
            Ok(mut result) => {
                attach_install_verification(&mut result, &request, &bundle_root);
                if !request.dry_run {
                    if let Some(name) = result
                        .get("server_name")
                        .and_then(serde_json::Value::as_str)
                        .filter(|value| !value.trim().is_empty())
                    {
                        instruction_names.insert(name.to_string());
                    }
                }
                results.push(result);
            }
            Err(error) if requested_client == "all" => {
                results.push(json!({
                    "action": "failed",
                    "client": client,
                    "scope": &request.scope,
                    "server_name": &request.name,
                    "method": "file_adapter",
                    "path": serde_json::Value::Null,
                    "target_locality": serde_json::Value::Null,
                    "legacy_cleanup": {"action": "not_run"},
                    "error": error,
                }));
            }
            Err(error) => return Err(error),
        }
    }

    if !request.dry_run && !instruction_names.is_empty() {
        install_instruction_blocks_with_servers(
            &repository_root,
            &instruction_names.into_iter().collect::<Vec<_>>(),
        )?;
    }

    if requested_client == "all" {
        Ok(json!({ "results": results }))
    } else {
        results
            .into_iter()
            .next()
            .ok_or_else(|| "no MCP install result was produced".to_string())
    }
}

mod outcome;
mod verification;
pub use outcome::{has_partial_migration_failure, has_verification_failure};
use verification::attach_install_verification;
fn install_single_mcp_client(
    repository_root: &Path,
    bundle_root: &Path,
    request: &McpInstallRequest,
    client: String,
) -> Result<serde_json::Value, String> {
    let normalized_scope = request.scope.trim().to_ascii_lowercase();
    let probe_descriptor = build_descriptor(
        DEFAULT_SERVER_NAME.to_string(),
        bundle_root,
        repository_root,
    );
    let resolved = resolve_mcp_target(
        &client,
        &normalized_scope,
        &probe_descriptor,
        request.client_config_path.clone(),
    )?;
    let server_name = resolve_server_name(request.name.as_deref(), &resolved, repository_root)?;
    let descriptor = build_descriptor(server_name.clone(), bundle_root, repository_root);
    let legacy_migration = plan_legacy_migration(&resolved, &descriptor)?;
    let legacy_server_names = if resolved.locality == McpTargetLocality::Manual {
        vec![DEFAULT_SERVER_NAME.to_string()]
    } else {
        Vec::new()
    };
    let mut payload = install_mcp_server(
        &descriptor,
        &McpClientInstallOptions {
            client: client.clone(),
            scope: normalized_scope.clone(),
            client_config_path: request.client_config_path.clone(),
            dry_run: request.dry_run,
            install_method: McpInstallMode::FileAdapter,
            existing_entry_policy: McpExistingEntryPolicy::RejectDifferent,
            legacy_server_names,
        },
    )?;
    let migration_recovery = legacy_migration.recovery_payload(&payload);
    let migration_result = apply_legacy_migration(legacy_migration, &descriptor, request.dry_run);
    merge_legacy_migration_result(
        &mut payload,
        migration_result,
        request.dry_run,
        migration_recovery,
    )?;
    Ok(payload)
}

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
