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

fn merge_legacy_migration_result(
    payload: &mut serde_json::Value,
    migration_result: Result<Option<serde_json::Value>, String>,
    dry_run: bool,
    migration_recovery: serde_json::Value,
) -> Result<(), String> {
    match migration_result {
        Ok(Some(shared_cleanup)) => {
            let mut legacy_cleanup = payload
                .get("legacy_cleanup")
                .cloned()
                .unwrap_or_else(|| json!({}));
            if let Some(action) = shared_cleanup
                .get("effective_action")
                .and_then(serde_json::Value::as_str)
            {
                legacy_cleanup["action"] = json!(action);
            }
            if let Some(preserved_as) = shared_cleanup.get("preserved_as") {
                legacy_cleanup["preserved_as"] = preserved_as.clone();
            }
            legacy_cleanup["shared_target"] = shared_cleanup;
            payload["legacy_cleanup"] = legacy_cleanup;
        }
        Ok(None) => {}
        Err(error) if !dry_run => {
            payload["action"] = json!("installed_but_migration_incomplete");
            payload["legacy_cleanup"] = json!({
                "action": "failed",
                "error": error,
                "recovery": migration_recovery,
            });
        }
        Err(error) => return Err(error),
    }
    Ok(())
}

fn resolve_server_name(
    requested_name: Option<&str>,
    target: &ResolvedMcpTarget,
    repository_root: &Path,
) -> Result<String, String> {
    if let Some(name) = requested_name
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        if matches!(
            target.locality,
            McpTargetLocality::Shared | McpTargetLocality::Manual
        ) && name == DEFAULT_SERVER_NAME
        {
            return Err(format!(
                "server name `{DEFAULT_SERVER_NAME}` is reserved for repository-local registrations"
            ));
        }
        return Ok(name.to_string());
    }
    Ok(match target.locality {
        McpTargetLocality::RepositoryLocal => DEFAULT_SERVER_NAME.to_string(),
        McpTargetLocality::Shared | McpTargetLocality::Manual => {
            format!(
                "{DEFAULT_SERVER_NAME}_{}_{}",
                sanitized_repo_name(repository_root),
                repository_hash(repository_root)
            )
        }
    })
}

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

enum LegacyMigration {
    None,
    Remove {
        target: ResolvedMcpTarget,
    },
    Rename {
        target: ResolvedMcpTarget,
        destination_name: String,
    },
}

impl LegacyMigration {
    fn recovery_payload(&self, install_payload: &serde_json::Value) -> serde_json::Value {
        let (shared_target, preserved_as) = match self {
            Self::None => return serde_json::Value::Null,
            Self::Remove { target } => (target, None),
            Self::Rename {
                target,
                destination_name,
            } => (target, Some(destination_name.as_str())),
        };
        json!({
            "instruction": "The repository-local registration is valid. Restore access to the shared configuration, resolve any destination conflict, and rerun the same install command; the local write is idempotent.",
            "local_config": install_payload.get("path").cloned().unwrap_or(serde_json::Value::Null),
            "shared_config": shared_target.path.as_ref().map(|path| path.to_string_lossy().to_string()),
            "legacy_name": DEFAULT_SERVER_NAME,
            "preserved_as": preserved_as,
        })
    }
}

fn plan_legacy_migration(
    target: &ResolvedMcpTarget,
    descriptor: &McpServerDescriptor,
) -> Result<LegacyMigration, String> {
    if target.locality == McpTargetLocality::Manual {
        return Ok(LegacyMigration::None);
    }
    let shared_target = if target.locality == McpTargetLocality::Shared {
        target.clone()
    } else {
        let Some(shared_target) = shared_cleanup_target(target, descriptor)? else {
            return Ok(LegacyMigration::None);
        };
        shared_target
    };
    let Some(legacy) = inspect_mcp_server(DEFAULT_SERVER_NAME, &shared_target)? else {
        return Ok(LegacyMigration::None);
    };
    let legacy_bundle = configured_bundle_path(&legacy.args)?;
    let current_bundle = configured_bundle_path(&descriptor.args)?;
    if legacy_bundle == current_bundle {
        return Ok(LegacyMigration::Remove {
            target: shared_target,
        });
    }
    let legacy_repository = legacy_bundle.parent().ok_or_else(|| {
        "legacy k-wiki bundle does not have a repository parent directory".to_string()
    })?;
    let destination_name = format!(
        "{DEFAULT_SERVER_NAME}_{}_{}",
        sanitized_repo_name(legacy_repository),
        repository_hash(legacy_repository)
    );
    rename_mcp_server(
        DEFAULT_SERVER_NAME,
        &destination_name,
        &McpClientRenameOptions {
            target: shared_target.clone(),
            dry_run: true,
        },
    )?;
    Ok(LegacyMigration::Rename {
        target: shared_target,
        destination_name,
    })
}

fn configured_bundle_path(args: &[String]) -> Result<PathBuf, String> {
    if args.len() != 2 || args.first().map(String::as_str) != Some("mcp") {
        return Err(
            "legacy k-wiki registration must use args [\"mcp\", \"<bundle-path>\"]".to_string(),
        );
    }
    let bundle = PathBuf::from(&args[1]).canonicalize().map_err(|error| {
        format!(
            "legacy k-wiki bundle {} could not be resolved: {error}",
            args[1]
        )
    })?;
    if !bundle.is_dir() || !bundle.join("index.md").is_file() {
        return Err(format!(
            "legacy k-wiki bundle {} is not a usable OKF bundle",
            bundle.display()
        ));
    }
    Ok(bundle)
}

fn apply_legacy_migration(
    migration: LegacyMigration,
    descriptor: &McpServerDescriptor,
    dry_run: bool,
) -> Result<Option<serde_json::Value>, String> {
    let result = match migration {
        LegacyMigration::None => return Ok(None),
        LegacyMigration::Remove { target } => remove_mcp_server(
            DEFAULT_SERVER_NAME,
            &McpClientRemovalOptions { target, dry_run },
        )
        .map(|mut result| {
            result["effective_action"] = json!("removed");
            result
        }),
        LegacyMigration::Rename {
            target,
            destination_name,
        } => rename_mcp_server(
            DEFAULT_SERVER_NAME,
            &destination_name,
            &McpClientRenameOptions { target, dry_run },
        )
        .map(|mut result| {
            result["effective_action"] = json!("renamed");
            result["preserved_as"] = json!(destination_name);
            result
        }),
    };
    result.map(Some).map_err(|error| {
        if dry_run {
            format!(
                "dry run could not inspect the shared legacy `{DEFAULT_SERVER_NAME}` registration: {error}. No files were changed"
            )
        } else {
            format!(
                "partial migration: installed `{}` but failed to preserve the shared legacy `{DEFAULT_SERVER_NAME}` registration: {error}. The new registration was kept and not rolled back",
                descriptor.name
            )
        }
    })
}

fn shared_cleanup_target(
    target: &ResolvedMcpTarget,
    descriptor: &McpServerDescriptor,
) -> Result<Option<ResolvedMcpTarget>, String> {
    match target.client.as_str() {
        "codex" => resolve_mcp_target("codex", "user", descriptor, None).map(Some),
        "claude" | "claude-project" => {
            resolve_mcp_target("claude", "local", descriptor, None).map(Some)
        }
        "generic" => resolve_mcp_target("generic", "local", descriptor, None).map(Some),
        "hermes" | "lmstudio" | "openclaw" => {
            resolve_mcp_target(&target.client, "user", descriptor, None).map(Some)
        }
        _ => Ok(None),
    }
}

fn sanitized_repo_name(repository_root: &Path) -> String {
    let source = repository_root
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("repository");
    let normalized = source
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() {
                character.to_ascii_lowercase()
            } else if character == '-' || character == '_' {
                character
            } else {
                '_'
            }
        })
        .collect::<String>();
    let trimmed = normalized.trim_matches(['.', '_', '-']);
    if trimmed.is_empty() {
        "repository".to_string()
    } else {
        trimmed.to_string()
    }
}

fn repository_hash(repository_root: &Path) -> String {
    let normalized = repository_root.to_string_lossy().replace('\\', "/");
    let normalized = if cfg!(windows) {
        normalized.to_ascii_lowercase()
    } else {
        normalized
    };
    let digest = Sha256::digest(normalized.as_bytes());
    digest
        .iter()
        .take(4)
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>()
}

mod root;
#[cfg(test)]
mod tests;
