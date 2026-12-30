use super::*;
impl PublicGraphRefreshConsumer {
    pub fn new(repository_root: impl Into<std::path::PathBuf>) -> Self {
        Self {
            api: codebase_graph::api::CodebaseGraphApi::new(),
            repository_root: repository_root.into(),
        }
    }
}

impl GraphRefreshConsumer for PublicGraphRefreshConsumer {
    fn refresh_graph(&mut self, changed_paths: &[String]) -> Result<(), RefreshFailure> {
        use codebase_graph::api::{OperationRequest, OutputFormat, RefreshRequest, RepoSelector};

        self.api
            .execute_operation(&OperationRequest::Refresh(RefreshRequest {
                repo: RepoSelector {
                    repo_root: Some(self.repository_root.clone()),
                    config_path: None,
                    db_path: None,
                    manifest_path: None,
                },
                paths: changed_paths.to_vec(),
                mode: "changed".to_string(),
                include_fts: false,
                parallel: true,
                progress: false,
                output_format: OutputFormat::Typed,
            }))
            .map(|_| ())
            .map_err(|error| RefreshFailure::new(error.code, error.retryable))
    }
}
