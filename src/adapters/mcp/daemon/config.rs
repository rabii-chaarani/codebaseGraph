use super::probe::endpoint_port;
use crate::api::context::{
    bind_repo_selector, read_install_config, resolve_identity_path, resolve_repository_root,
};
use crate::api::RepoSelector;
use sha2::{Digest, Sha256};
use std::env;
use std::path::{Path, PathBuf};

const DAEMON_STATE_FILE: &str = "mcp-daemon.json";
const DAEMON_FAILURE_FILE: &str = "mcp-daemon-failure.json";
const DAEMON_LOCK_FILE: &str = "mcp-daemon.lock";

#[derive(Debug, Clone)]
pub(crate) struct McpDaemonOptions {
    pub(crate) repo_root: Option<PathBuf>,
    pub(crate) config: Option<PathBuf>,
    pub(crate) port: Option<u16>,
}

impl McpDaemonOptions {
    pub(crate) fn parse(args: &[String]) -> Result<Self, String> {
        let mut options = Self {
            repo_root: None,
            config: None,
            port: None,
        };
        let mut index = 0;
        while index < args.len() {
            match args[index].as_str() {
                "--repo-root" => {
                    options.repo_root = Some(PathBuf::from(required(args, index, "--repo-root")?));
                    index += 2;
                }
                "--config" => {
                    options.config = Some(PathBuf::from(required(args, index, "--config")?));
                    index += 2;
                }
                "--port" => {
                    let port = required(args, index, "--port")?
                        .parse::<u16>()
                        .map_err(|_| "--port must be between 1 and 65535".to_string())?;
                    if port == 0 {
                        return Err("--port must be between 1 and 65535".to_string());
                    }
                    options.port = Some(port);
                    index += 2;
                }
                other => return Err(format!("unknown mcp daemon option: {other}")),
            }
        }
        Ok(options)
    }

    fn config_path(&self) -> Result<PathBuf, String> {
        if let Some(path) = self.config.as_ref() {
            return Ok(absolutize(path));
        }
        let repo_root = resolve_repository_root(self.repo_root.as_deref())?;
        Ok(repo_root.join(".codebaseGraph/config.json"))
    }
}

fn required<'a>(args: &'a [String], index: usize, option: &str) -> Result<&'a str, String> {
    args.get(index + 1)
        .map(String::as_str)
        .ok_or_else(|| format!("{option} requires a value"))
}

#[derive(Debug, Clone)]
pub(crate) struct McpDaemonSpec {
    pub(crate) config_path: PathBuf,
    pub(crate) repo_root: PathBuf,
    pub(crate) state_dir: PathBuf,
    pub(crate) port: u16,
    pub(crate) endpoint: String,
    pub(crate) repository_fingerprint: String,
    pub(crate) service_id: String,
    pub(super) executable: PathBuf,
}

impl McpDaemonSpec {
    pub(crate) fn from_options(options: &McpDaemonOptions) -> Result<Self, String> {
        let config_path = options.config_path()?;
        let spec = Self::from_config(&config_path, options.port)?;
        if let Some(explicit_root) = options.repo_root.as_deref() {
            let bound = bind_repo_selector(&RepoSelector {
                repo_root: Some(explicit_root.to_path_buf()),
                config_path: Some(config_path.clone()),
                db_path: None,
                manifest_path: None,
            })?;
            if bound.repo_root.as_deref() != Some(spec.repo_root.as_path()) {
                return Err(format!(
                    "daemon repository root {} conflicts with config-selected root {}",
                    bound
                        .repo_root
                        .as_deref()
                        .map(Path::display)
                        .map(|value| value.to_string())
                        .unwrap_or_else(|| "unknown".to_string()),
                    spec.repo_root.display()
                ));
            }
        }
        Ok(spec)
    }

    pub(crate) fn from_config(
        config_path: &Path,
        port_override: Option<u16>,
    ) -> Result<Self, String> {
        let supplied_config_path = absolutize(config_path);
        let bound = bind_repo_selector(&RepoSelector {
            repo_root: None,
            config_path: Some(supplied_config_path),
            db_path: None,
            manifest_path: None,
        })?;
        let config_path = bound
            .config_path
            .ok_or_else(|| "daemon selector did not resolve an install config".to_string())?;
        let config = read_install_config(&config_path)?;
        let repo_root = bound
            .repo_root
            .ok_or_else(|| "daemon repository selector did not resolve a root".to_string())?;
        let fingerprint = repository_fingerprint(&repo_root);
        let persisted_http = config.mcp.as_ref().and_then(|mcp| mcp.http.as_ref());
        let persisted_port = persisted_http.and_then(|http| endpoint_port(&http.url));
        let port = port_override
            .or(persisted_port)
            .unwrap_or_else(|| stable_daemon_port(&repo_root));
        let endpoint = format!("http://127.0.0.1:{port}/mcp");
        let service_id = persisted_http
            .map(|http| http.service_id.trim())
            .filter(|value| !value.is_empty())
            .map(str::to_string)
            .unwrap_or_else(|| service_id(&fingerprint));
        let state_dir = config
            .state_dir
            .map(|path| resolve_identity_path(&path, Some(&config_path)))
            .transpose()?
            .unwrap_or_else(|| repo_root.join(".codebaseGraph"));
        let executable = env::current_exe()
            .map_err(|error| format!("failed to resolve codebase-graph executable: {error}"))?;
        Ok(Self {
            config_path,
            repo_root,
            state_dir,
            port,
            endpoint,
            repository_fingerprint: fingerprint,
            service_id,
            executable,
        })
    }

    pub(crate) fn state_path(&self) -> PathBuf {
        self.state_dir.join(DAEMON_STATE_FILE)
    }

    pub(super) fn failure_path(&self) -> PathBuf {
        self.state_dir.join(DAEMON_FAILURE_FILE)
    }

    pub(super) fn lock_path(&self) -> PathBuf {
        self.state_dir.join(DAEMON_LOCK_FILE)
    }

    pub(super) fn launch_args(&self) -> Vec<String> {
        vec![
            "mcp".to_string(),
            "daemon".to_string(),
            "serve".to_string(),
            "--config".to_string(),
            self.config_path.to_string_lossy().to_string(),
            "--port".to_string(),
            self.port.to_string(),
        ]
    }
}

pub(crate) fn repository_fingerprint(repo_root: &Path) -> String {
    let canonical = repo_root
        .canonicalize()
        .unwrap_or_else(|_| absolutize(repo_root));
    hex_digest(canonical.to_string_lossy().as_bytes())
}

pub(crate) fn stable_daemon_port(repo_root: &Path) -> u16 {
    let digest = Sha256::digest(repository_fingerprint(repo_root).as_bytes());
    let value = u16::from_be_bytes([digest[0], digest[1]]);
    41_000 + (value % 8_000)
}

pub(crate) fn service_id(fingerprint: &str) -> String {
    format!("io.codebasegraph.mcp.{}", &fingerprint[..16])
}

pub(super) fn hex_digest(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn absolutize(path: &Path) -> PathBuf {
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("."))
            .join(path)
    }
}
