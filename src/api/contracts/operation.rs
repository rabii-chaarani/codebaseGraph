use super::*;
impl OperationRequest {
    pub fn operation_name(&self) -> &str {
        match self {
            Self::Health(_) => "health",
            Self::Search(_) => "search",
            Self::Context(_) => "context",
            Self::Query(_) => "query",
            Self::Materialize(_) => "materialize",
            Self::Plan(_) => "plan",
            Self::Catalog { kind, .. } => kind,
            Self::Setup(_) | Self::Reinstall(_) | Self::Uninstall(_) | Self::InstallMcp(_) => {
                self.lifecycle_name()
            }
            Self::Refresh(_) => "refresh",
        }
    }
}
