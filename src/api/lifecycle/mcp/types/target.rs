use super::*;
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

#[derive(Debug, Clone)]
pub struct ResolvedMcpTarget {
    pub client: String,
    pub scope: String,
    pub locality: McpTargetLocality,
    pub path: Option<PathBuf>,
}

mod locality;
