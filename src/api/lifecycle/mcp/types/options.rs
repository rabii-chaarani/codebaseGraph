use super::*;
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
pub struct McpClientRemovalOptions {
    pub target: ResolvedMcpTarget,
    pub dry_run: bool,
}

#[derive(Debug, Clone)]
pub struct McpClientRenameOptions {
    pub target: ResolvedMcpTarget,
    pub dry_run: bool,
}
