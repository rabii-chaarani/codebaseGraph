use super::*;
impl PublicGraphClient {
    pub fn new() -> Self {
        Self::default()
    }
}

impl GraphClient for PublicGraphClient {
    fn search(&self, repository_root: &Path, query: &str, limit: usize) -> Result<Value, String> {
        use codebase_graph::api::{OperationRequest, OutputFormat, SearchRequest};
        let response = self
            .api
            .execute_operation(&OperationRequest::Search(SearchRequest {
                repo: selector(repository_root),
                query: query.to_string(),
                layer: "semantic".to_string(),
                profile: "brief".to_string(),
                limit: limit.min(MAX_RESULTS),
                budget: 600,
                context_limit: 0,
                max_depth: Some(1),
                detail: "slim".to_string(),
                output_format: OutputFormat::Typed,
            }))
            .map_err(|_| "graph context unavailable".to_string())?;
        Ok(response.payload)
    }

    fn context(
        &self,
        repository_root: &Path,
        node_id: &str,
        node_type: &str,
        limit: usize,
    ) -> Result<Value, String> {
        use codebase_graph::api::{ContextRequest, OperationRequest, OutputFormat};
        let response = self
            .api
            .execute_operation(&OperationRequest::Context(ContextRequest {
                repo: selector(repository_root),
                query: None,
                layer: "semantic".to_string(),
                profile: "definitions".to_string(),
                limit: limit.min(MAX_RESULTS),
                budget: 600,
                context_limit: 2,
                max_depth: Some(1),
                detail: "slim".to_string(),
                node_id: Some(node_id.to_string()),
                node_type: Some(node_type.to_string()),
                output_format: OutputFormat::Typed,
            }))
            .map_err(|_| "graph context unavailable".to_string())?;
        Ok(response.payload)
    }
}

fn selector(repository_root: &Path) -> codebase_graph::api::RepoSelector {
    codebase_graph::api::RepoSelector {
        repo_root: Some(repository_root.to_path_buf()),
        config_path: None,
        db_path: None,
        manifest_path: None,
    }
}
