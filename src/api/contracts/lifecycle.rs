use super::*;
impl OperationRequest {
    pub(super) fn lifecycle_name(&self) -> &'static str {
        match self {
            Self::Setup(_) => "setup",
            Self::Reinstall(_) => "reinstall",
            Self::Uninstall(_) => "uninstall",
            Self::InstallMcp(_) => "mcp-install",
            _ => unreachable!("only lifecycle requests are dispatched here"),
        }
    }
}
