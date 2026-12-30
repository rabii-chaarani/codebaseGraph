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
    pub(crate) operations: BTreeMap<&'static str, RegisteredOperation>,
}

type OperationHandler =
    fn(&OperationRequest, Option<&RepoRuntime>) -> Result<OperationResponse, ApiError>;

#[derive(Debug, Clone, Copy)]
pub(crate) struct RegisteredOperation {
    pub(super) descriptor: OperationDescriptor,
    pub(super) handler: OperationHandler,
}

impl ApiCore {
    pub(crate) fn register_operations(&self) -> OperationRegistry {
        if crate::api::syntax_v6() {
            return build_registry(
                crate::api::syntax::descriptors()
                    .chain(writes::OPERATIONS)
                    .chain(repository::OPERATIONS),
            );
        }
        let operations = graph::OPERATIONS
            .into_iter()
            .chain(writes::OPERATIONS)
            .chain(catalog::OPERATIONS)
            .chain(repository::OPERATIONS);
        build_registry(operations)
    }
    pub(crate) fn resolve_operation(&self, id: &str) -> Option<RegisteredOperation> {
        self.register_operations().operations.get(id).copied()
    }

    pub(crate) fn resolve_mcp_operation(&self, tool_name: &str) -> Option<OperationDescriptor> {
        self.operations()
            .into_iter()
            .find(|operation| operation.mcp_tool_name == Some(tool_name))
    }

    pub(crate) fn operations(&self) -> Vec<OperationDescriptor> {
        let mut items: Vec<_> = self
            .register_operations()
            .operations
            .values()
            .map(|operation| operation.descriptor)
            .collect();
        items.sort_by_key(|descriptor| descriptor.id);
        items
    }
}

mod catalog;
mod graph;
mod repository;
mod schema;
mod writes;
use schema::*;
mod build;
mod lifecycle;
mod resolve;
pub(super) use build::*;
pub(super) fn dispatch_operation(
    request: &OperationRequest,
    operation: &RegisteredOperation,
    runtime: Option<&RepoRuntime>,
) -> Result<OperationResponse, ApiError> {
    (operation.handler)(request, runtime)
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
    let tools = graph::OPERATIONS.map(|op| op.mcp_tool_name.unwrap());
    assert_eq!(
        tools,
        [
            "graph_health",
            "graph_search",
            "graph_context",
            "graph_query",
            "graph_change_impact"
        ]
    );
}
