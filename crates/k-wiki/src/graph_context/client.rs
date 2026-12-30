use super::*;
use codebase_graph::api::{OperationInvocation, OutputFormat};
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
}

impl GraphClient for PublicGraphClient {
    fn search(&self, repository_root: &Path, query: &str, limit: usize) -> Result<Value, String> {
        self.syntax(
            repository_root,
            "search",
            json!({"query":query,"limit":limit.min(MAX_RESULTS)}),
        )
    }

    fn context(
        &self,
        repository_root: &Path,
        node_id: &str,
        _node_type: &str,
        limit: usize,
    ) -> Result<Value, String> {
        let id: codebase_graph::api::SyntaxNodeId =
            serde_json::from_str(node_id).map_err(unavailable)?;
        self.syntax(
            repository_root,
            "context",
            json!({"node_id":id,"relation":"parent","limit":limit.min(MAX_RESULTS)}),
        )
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
