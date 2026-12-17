use super::*;
impl McpDaemonSpec {
    pub(crate) fn state_path(&self) -> PathBuf {
        self.state_dir.join(DAEMON_STATE_FILE)
    }

    pub(in crate::adapters::mcp::daemon) fn failure_path(&self) -> PathBuf {
        self.state_dir.join(DAEMON_FAILURE_FILE)
    }

    pub(in crate::adapters::mcp::daemon) fn lock_path(&self) -> PathBuf {
        self.state_dir.join(DAEMON_LOCK_FILE)
    }

    pub(in crate::adapters::mcp::daemon) fn launch_args(&self) -> Vec<String> {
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
use super::super::identity::absolutize;
use crate::api::context::resolve_repository_root;
impl McpDaemonOptions {
    pub(super) fn config_path(&self) -> Result<PathBuf, String> {
        if let Some(path) = self.config.as_ref() {
            return Ok(absolutize(path));
        }
        let repo_root = resolve_repository_root(self.repo_root.as_deref())?;
        Ok(repo_root.join(".codebaseGraph/config.json"))
    }
}
