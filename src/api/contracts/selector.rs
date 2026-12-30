use super::*;
impl OperationRequest {
    pub fn repo_selector(&self) -> Option<&RepoSelector> {
        match self {
            Self::Materialize(request) | Self::Plan(request) => Some(&request.repo),
            Self::Setup(request) | Self::Reinstall(request) | Self::Uninstall(request) => {
                Some(&request.repo)
            }
            Self::InstallMcp(request) => Some(&request.repo),
            Self::Refresh(request) => Some(&request.repo),
        }
    }
}
