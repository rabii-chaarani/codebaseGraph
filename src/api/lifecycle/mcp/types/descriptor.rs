use super::*;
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

mod json;
mod stdio;
