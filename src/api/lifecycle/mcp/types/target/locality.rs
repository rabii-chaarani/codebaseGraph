use super::*;
impl McpTargetLocality {
    pub(in crate::api::lifecycle::mcp) fn as_str(self) -> &'static str {
        match self {
            Self::RepositoryLocal => "repository_local",
            Self::Shared => "shared",
            Self::Manual => "manual",
        }
    }
}
