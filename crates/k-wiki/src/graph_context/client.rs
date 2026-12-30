use super::*;
use codebase_graph::api::{syntax_v6, OperationInvocation, OutputFormat};
use serde_json::json;

fn unavailable<E>(_: E) -> String {
    "graph context unavailable".to_string()
}

impl PublicGraphClient {
    pub fn new() -> Self {
        Self::default()
    }

    fn syntax(&self, root: &Path, operation: &str, arguments: Value) -> Result<Value, String> {
        let invocation = OperationInvocation {
            repo: selector(root),
            arguments,
            output_format: OutputFormat::Typed,
        };
        self.api
            .execute_invocation(operation, &invocation)
            .map(|response| response.payload)
            .map_err(unavailable)
    }

    fn legacy_context(
        &self,
        repository_root: &Path,
        node_id: &str,
        node_type: &str,
        limit: usize,
    ) -> Result<Value, String> {
        use codebase_graph::api::{ContextRequest, OperationRequest};
        let response = self
            .api
            .execute_operation(&OperationRequest::Context(ContextRequest {
                repo: selector(repository_root),
                query: None,
                layer: "semantic".to_string(),
                profile: "definitions".to_string(),
                limit,
                budget: 600,
                context_limit: 2,
                max_depth: Some(1),
                detail: "slim".to_string(),
                node_id: Some(node_id.to_string()),
                node_type: Some(node_type.to_string()),
                output_format: OutputFormat::Typed,
            }))
            .map_err(unavailable)?;
        Ok(response.payload)
    }
}

impl GraphClient for PublicGraphClient {
    fn search(&self, repository_root: &Path, query: &str, limit: usize) -> Result<Value, String> {
        use codebase_graph::api::{OperationRequest, SearchRequest};
        let limit = limit.min(MAX_RESULTS);
        if syntax_v6() {
            return self.syntax(
                repository_root,
                "search",
                json!({"query":query,"limit":limit}),
            );
        }
        let response = self
            .api
            .execute_operation(&OperationRequest::Search(SearchRequest {
                repo: selector(repository_root),
                query: query.to_string(),
                layer: "semantic".to_string(),
                profile: "brief".to_string(),
                limit,
                budget: 600,
                context_limit: 0,
                max_depth: Some(1),
                detail: "slim".to_string(),
                output_format: OutputFormat::Typed,
            }))
            .map_err(unavailable)?;
        Ok(response.payload)
    }

    fn context(
        &self,
        repository_root: &Path,
        node_id: &str,
        node_type: &str,
        limit: usize,
    ) -> Result<Value, String> {
        let limit = limit.min(MAX_RESULTS);
        if syntax_v6() {
            let id: codebase_graph::api::SyntaxNodeId =
                serde_json::from_str(node_id).map_err(unavailable)?;
            return self.syntax(
                repository_root,
                "context",
                json!({"node_id":id,"relation":"parent","limit":limit}),
            );
        }
        self.legacy_context(repository_root, node_id, node_type, limit)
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
