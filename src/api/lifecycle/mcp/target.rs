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

pub fn resolve_mcp_target(
    client: &str,
    scope: &str,
    descriptor: &McpServerDescriptor,
    client_config_path: Option<PathBuf>,
) -> Result<ResolvedMcpTarget, String> {
    let client = client.trim().to_ascii_lowercase();
    if client == "all" || !supported_mcp_clients().contains(&client.as_str()) {
        return Err(format!("unsupported MCP client target: {client}"));
    }
    let requested_scope = scope.trim().to_ascii_lowercase();
    if !matches!(requested_scope.as_str(), "local" | "user" | "project") {
        return Err("MCP target scope must be local, user, or project".to_string());
    }
    let scope = install_scope(&client, &requested_scope);
    let adapter = adapter_id(&client, &scope).to_string();
    let locality = resolve_target_locality(
        &adapter,
        &scope,
        client_config_path.as_deref(),
        &descriptor.repo_root,
    )?;
    let path = match locality {
        McpTargetLocality::Manual => None,
        _ => Some(match client_config_path {
            Some(path) => absolutize_path(&path),
            None => crate::client_config::default_client_config_path(
                &adapter,
                &scope,
                &descriptor.repo_root,
            )?,
        }),
    };
    Ok(ResolvedMcpTarget {
        client,
        scope,
        locality,
        path,
    })
}

fn resolve_target_locality(
    adapter: &str,
    scope: &str,
    explicit_path: Option<&Path>,
    repo_root: &Path,
) -> Result<McpTargetLocality, String> {
    if manual_metadata_client(adapter) {
        return Ok(McpTargetLocality::Manual);
    }
    if let Some(path) = explicit_path {
        let repo_root = repo_root.canonicalize().map_err(|error| {
            format!(
                "failed to resolve repository root {}: {error}",
                repo_root.display()
            )
        })?;
        let absolute = normalize_existing_or_absolute_path(&absolutize_path(path));
        return Ok(if absolute.starts_with(&repo_root) {
            McpTargetLocality::RepositoryLocal
        } else {
            McpTargetLocality::Shared
        });
    }
    Ok(match adapter {
        "codex" => {
            if scope == "user" {
                McpTargetLocality::Shared
            } else {
                McpTargetLocality::RepositoryLocal
            }
        }
        "claude-project" | "github-copilot" => McpTargetLocality::RepositoryLocal,
        "generic" => {
            if scope == "project" {
                McpTargetLocality::RepositoryLocal
            } else {
                McpTargetLocality::Shared
            }
        }
        "claude" => {
            if scope == "project" {
                McpTargetLocality::RepositoryLocal
            } else {
                McpTargetLocality::Shared
            }
        }
        "lmstudio" | "hermes" | "openclaw" => McpTargetLocality::Shared,
        _ => McpTargetLocality::Shared,
    })
}

fn absolutize_path(path: &Path) -> PathBuf {
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("."))
            .join(path)
    }
}

fn normalize_existing_or_absolute_path(path: &Path) -> PathBuf {
    if let Ok(canonical) = path.canonicalize() {
        return canonical;
    }
    let absolute = absolutize_path(path);
    let mut candidate = absolute.as_path();
    while let Some(parent) = candidate.parent() {
        if let Ok(canonical_parent) = parent.canonicalize() {
            if let Ok(suffix) = absolute.strip_prefix(parent) {
                return normalize_path_components(&canonical_parent.join(suffix));
            }
            break;
        }
        candidate = parent;
    }
    normalize_path_components(&absolute)
}

fn normalize_path_components(path: &Path) -> PathBuf {
    let mut normalized = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                if matches!(
                    normalized.components().next_back(),
                    Some(Component::Normal(_))
                ) {
                    normalized.pop();
                }
            }
            Component::Prefix(_) | Component::RootDir | Component::Normal(_) => {
                normalized.push(component.as_os_str());
            }
        }
    }
    normalized
}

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

pub(crate) fn expand_path(value: &str) -> PathBuf {
    if let Some(rest) = value.strip_prefix("~/") {
        return home_dir().join(rest);
    }
    let path = PathBuf::from(value);
    if path.is_absolute() {
        path
    } else {
        env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("."))
            .join(path)
    }
}

fn home_dir() -> PathBuf {
    env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}
