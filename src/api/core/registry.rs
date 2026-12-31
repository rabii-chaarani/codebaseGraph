use super::ApiCore;
use crate::api::context::RepoRuntime;
use crate::api::contracts::{ApiError, OperationRequest, OperationResponse, OutputFormat};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy)]
pub struct OperationDescriptor {
    pub id: &'static str,
    pub summary: &'static str,
    pub request_schema: fn() -> serde_json::Value,
    pub surfaces: &'static [&'static str],
    pub supported_outputs: &'static [OutputFormat],
    pub mcp_tool_name: Option<&'static str>,
}

impl OperationDescriptor {
    pub fn required_fields(&self) -> &'static [&'static str] {
        crate::api::normalization::required_fields(self.id)
    }
}

#[derive(Debug, Clone)]
pub(crate) struct OperationRegistry {
    pub(crate) operations: BTreeMap<&'static str, OperationDescriptor>,
}

type OperationHandler =
    fn(&OperationRequest, Option<&RepoRuntime>) -> Result<OperationResponse, ApiError>;

impl ApiCore {
    pub(crate) fn register_operations(&self) -> OperationRegistry {
        build_registry(
            crate::api::syntax::descriptors()
                .chain(writes::OPERATIONS)
                .chain(repository::OPERATIONS),
        )
    }
    pub(crate) fn resolve_operation(&self, id: &str) -> Option<OperationDescriptor> {
        self.register_operations().operations.get(id).copied()
    }

    pub(crate) fn resolve_mcp_operation(&self, tool_name: &str) -> Option<OperationDescriptor> {
        self.operations()
            .into_iter()
            .find(|operation| operation.mcp_tool_name == Some(tool_name))
    }

    pub(crate) fn operations(&self) -> Vec<OperationDescriptor> {
        self.register_operations()
            .operations
            .into_values()
            .collect()
    }
}
fn empty_request_schema() -> serde_json::Value {
    serde_json::json!({})
}
mod repository;

mod writes;

mod build;
mod lifecycle;
mod resolve;
pub(super) use build::*;
pub(super) fn dispatch_operation(
    request: &OperationRequest,
    operation: &OperationDescriptor,
    runtime: Option<&RepoRuntime>,
) -> Result<OperationResponse, ApiError> {
    resolve::handler(operation.id)(request, runtime)
}
#[cfg(test)]
#[test]
fn registration_requires_supported_outputs() {
    let invalid = OperationDescriptor {
        id: "test",
        summary: "test",
        request_schema: empty_request_schema,
        surfaces: &["api"],
        supported_outputs: &[],
        mcp_tool_name: None,
    };
    assert!(std::panic::catch_unwind(|| build::validate(&invalid)).is_err());
}

#[cfg(test)]
#[test]
fn graph_operations_retain_tool_names() {
    let tools: Vec<_> = ApiCore::new()
        .operations()
        .into_iter()
        .filter_map(|op| op.mcp_tool_name)
        .collect();
    assert_eq!(
        tools,
        [
            "graph_calls",
            "graph_context",
            "graph_health",
            "graph_impact",
            "graph_query",
            "graph_query_helpers",
            "graph_references",
            "graph_resolve",
            "graph_schema",
            "graph_search",
            "graph_syntax"
        ]
    );
}
