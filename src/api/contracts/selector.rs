use super::*;
impl OperationRequest {
    pub fn repo_selector(&self) -> Option<&RepoSelector> {
        match self {
            Self::Health(request) => Some(&request.repo),
            Self::Search(request) => Some(&request.repo),
            Self::Context(request) => Some(&request.repo),
            Self::Query(request) => Some(&request.repo),
            Self::Materialize(request) | Self::Plan(request) => Some(&request.repo),
            Self::Catalog { .. } => None,
            Self::Setup(request) | Self::Reinstall(request) | Self::Uninstall(request) => {
                Some(&request.repo)
            }
            Self::InstallMcp(request) => Some(&request.repo),
            Self::Refresh(request) => Some(&request.repo),
        }
    }
}
