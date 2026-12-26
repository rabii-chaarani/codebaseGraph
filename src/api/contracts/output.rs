use super::*;
impl OperationRequest {
    pub fn output_format(&self) -> OutputFormat {
        match self {
            Self::Catalog { output_format, .. }
            | Self::Health(HealthRequest { output_format, .. })
            | Self::Search(SearchRequest { output_format, .. })
            | Self::Context(ContextRequest { output_format, .. })
            | Self::Query(QueryRequest { output_format, .. })
            | Self::Materialize(MaterializationRequest { output_format, .. })
            | Self::Plan(MaterializationRequest { output_format, .. })
            | Self::Setup(RepositoryLifecycleRequest { output_format, .. })
            | Self::Reinstall(RepositoryLifecycleRequest { output_format, .. })
            | Self::Uninstall(RepositoryLifecycleRequest { output_format, .. })
            | Self::InstallMcp(McpInstallRequest { output_format, .. })
            | Self::Refresh(RefreshRequest { output_format, .. }) => *output_format,
        }
    }
}
