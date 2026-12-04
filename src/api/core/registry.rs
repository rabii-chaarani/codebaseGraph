use super::handlers::{
    handle_catalog, handle_context, handle_health, handle_materialize, handle_mcp_install,
    handle_plan, handle_query, handle_refresh, handle_reinstall, handle_search, handle_setup,
    handle_uninstall,
};
use super::ApiCore;
use crate::api::catalog::supported_syntax_languages;
use crate::api::context::RepoRuntime;
use crate::api::contracts::{ApiError, OperationRequest, OperationResponse, OutputFormat};
use crate::api::normalization::{
    DEFAULT_CONTEXT_LIMIT, DEFAULT_DETAIL, DEFAULT_LAYER, DEFAULT_PROFILE, DEFAULT_QUERY_LIMIT,
    DEFAULT_SEARCH_BUDGET, DEFAULT_SEARCH_LIMIT,
};
use serde_json::json;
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
        let descriptors = [
            OperationDescriptor {
                id: "health",
                summary: "Check codebase graph and manifest availability",
                request_schema: health_request_schema,
                surfaces: &["api", "cli", "mcp"],
                supported_outputs: &[OutputFormat::Typed, OutputFormat::Block],
                mcp_tool_name: Some("graph_health"),
            },
            OperationDescriptor {
                id: "search",
                summary: "Search for code graph entities",
                request_schema: search_request_schema,
                surfaces: &["api", "cli", "mcp"],
                supported_outputs: &[OutputFormat::Typed, OutputFormat::Block],
                mcp_tool_name: Some("graph_search"),
            },
            OperationDescriptor {
                id: "context",
                summary: "Return graph context for matches or explicit nodes",
                request_schema: context_request_schema,
                surfaces: &["api", "cli", "mcp"],
                supported_outputs: &[OutputFormat::Typed, OutputFormat::Block],
                mcp_tool_name: Some("graph_context"),
            },
            OperationDescriptor {
                id: "query",
                summary: "Execute read-only graph query",
                request_schema: query_request_schema,
                surfaces: &["api", "cli", "mcp"],
                supported_outputs: &[OutputFormat::Typed, OutputFormat::Block],
                mcp_tool_name: Some("graph_query"),
            },
            OperationDescriptor {
                id: "materialize",
                summary: "Scan and build full graph materialization",
                request_schema: empty_request_schema,
                surfaces: &["api", "cli"],
                supported_outputs: &[OutputFormat::Typed, OutputFormat::Block],
                mcp_tool_name: None,
            },
            OperationDescriptor {
                id: "plan",
                summary: "Plan materialization without database write",
                request_schema: empty_request_schema,
                surfaces: &["api", "cli"],
                supported_outputs: &[OutputFormat::Typed, OutputFormat::Block],
                mcp_tool_name: None,
            },
            OperationDescriptor {
                id: "schema",
                summary: "Return graph schema catalog",
                request_schema: empty_request_schema,
                surfaces: &["api", "cli", "mcp"],
                supported_outputs: &[OutputFormat::Typed, OutputFormat::Block],
                mcp_tool_name: Some("graph_schema"),
            },
            OperationDescriptor {
                id: "syntax",
                summary: "Return a language syntax catalog",
                request_schema: syntax_request_schema,
                surfaces: &["api", "cli", "mcp"],
                supported_outputs: &[OutputFormat::Typed, OutputFormat::Block],
                mcp_tool_name: Some("graph_syntax"),
            },
            OperationDescriptor {
                id: "query-helpers",
                summary: "Return query helper catalog",
                request_schema: empty_request_schema,
                surfaces: &["api", "cli", "mcp"],
                supported_outputs: &[OutputFormat::Typed, OutputFormat::Block],
                mcp_tool_name: Some("graph_query_helpers"),
            },
            OperationDescriptor {
                id: "architecture-queries",
                summary: "Return architecture query catalog",
                request_schema: architecture_queries_request_schema,
                surfaces: &["api", "cli", "mcp"],
                supported_outputs: &[OutputFormat::Typed, OutputFormat::Block],
                mcp_tool_name: Some("graph_architecture_queries"),
            },
            OperationDescriptor {
                id: "setup",
                summary: "Install graph state and optional MCP configuration",
                request_schema: empty_request_schema,
                surfaces: &["api", "cli"],
                supported_outputs: &[OutputFormat::Typed, OutputFormat::Block],
                mcp_tool_name: None,
            },
            OperationDescriptor {
                id: "reinstall",
                summary: "Rebuild graph state after backup/restore choreography",
                request_schema: empty_request_schema,
                surfaces: &["api", "cli"],
                supported_outputs: &[OutputFormat::Typed, OutputFormat::Block],
                mcp_tool_name: None,
            },
            OperationDescriptor {
                id: "uninstall",
                summary: "Remove graph state and related MCP configuration",
                request_schema: empty_request_schema,
                surfaces: &["api", "cli"],
                supported_outputs: &[OutputFormat::Typed, OutputFormat::Block],
                mcp_tool_name: None,
            },
            OperationDescriptor {
                id: "mcp-install",
                summary: "Register the graph tool with a supported client",
                request_schema: empty_request_schema,
                surfaces: &["api", "cli"],
                supported_outputs: &[OutputFormat::Typed, OutputFormat::Block],
                mcp_tool_name: None,
            },
            OperationDescriptor {
                id: "refresh",
                summary: "Refresh changed paths via incremental materialization",
                request_schema: empty_request_schema,
                surfaces: &["api", "cli"],
                supported_outputs: &[OutputFormat::Typed, OutputFormat::Block],
                mcp_tool_name: None,
            },
        ];

        build_registry(descriptors)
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

pub(super) fn build_registry(
    descriptors: impl IntoIterator<Item = OperationDescriptor>,
) -> OperationRegistry {
    let mut by_id = BTreeMap::new();
    for descriptor in descriptors {
        let handler: OperationHandler = match descriptor.id {
            "health" => handle_health,
            "search" => handle_search,
            "context" => handle_context,
            "query" => handle_query,
            "materialize" => handle_materialize,
            "plan" => handle_plan,
            "schema" | "syntax" | "query-helpers" | "architecture-queries" => handle_catalog,
            "setup" => handle_setup,
            "reinstall" => handle_reinstall,
            "uninstall" => handle_uninstall,
            "mcp-install" => handle_mcp_install,
            "refresh" => handle_refresh,
            id => panic!("operation {id} does not have a handler registration"),
        };
        assert!(
            !descriptor.supported_outputs.is_empty(),
            "operation {} must expose at least one output format",
            descriptor.id
        );
        assert_eq!(
            descriptor.surfaces.contains(&"mcp"),
            descriptor.mcp_tool_name.is_some(),
            "operation {} has inconsistent MCP exposure",
            descriptor.id
        );
        if by_id
            .insert(
                descriptor.id,
                RegisteredOperation {
                    descriptor,
                    handler,
                },
            )
            .is_some()
        {
            panic!("duplicate operation registration: {}", descriptor.id);
        }
    }
    OperationRegistry { operations: by_id }
}

fn health_request_schema() -> serde_json::Value {
    json!({
        "confirm_legacy_quiescence": {
            "type": "boolean",
            "default": false,
            "description": "Confirm all old daemons/helpers have been stopped and upgraded before this maintenance request. This operator precondition does not replace destination ownership checks."
        }
    })
}

fn empty_request_schema() -> serde_json::Value {
    json!({})
}

fn search_request_schema() -> serde_json::Value {
    json!({
        "query": {"type": "string"},
        "layer": {"type": "string", "enum": ["semantic", "syntax", "hybrid"], "default": DEFAULT_LAYER},
        "limit": {"type": "integer", "minimum": 1, "default": DEFAULT_SEARCH_LIMIT},
        "profile": {"type": "string", "default": DEFAULT_PROFILE},
        "budget": {"type": "integer", "minimum": 0, "default": DEFAULT_SEARCH_BUDGET},
        "context_limit": {"type": "integer", "minimum": 0, "default": DEFAULT_CONTEXT_LIMIT},
        "max_depth": {"type": "integer", "minimum": 0},
        "detail": {"type": "string", "enum": ["standard", "slim"], "default": DEFAULT_DETAIL},
    })
}

fn context_request_schema() -> serde_json::Value {
    json!({
        "query": {"type": "string"},
        "node_id": {"type": "string"},
        "node_type": {"type": "string"},
        "layer": {"type": "string", "enum": ["semantic", "syntax", "hybrid"], "default": DEFAULT_LAYER},
        "limit": {"type": "integer", "minimum": 1, "default": DEFAULT_SEARCH_LIMIT},
        "profile": {"type": "string", "default": DEFAULT_PROFILE},
        "budget": {"type": "integer", "minimum": 0, "default": DEFAULT_SEARCH_BUDGET},
        "context_limit": {"type": "integer", "minimum": 0, "default": DEFAULT_CONTEXT_LIMIT},
        "max_depth": {"type": "integer", "minimum": 0},
        "detail": {"type": "string", "enum": ["standard", "slim"], "default": DEFAULT_DETAIL},
    })
}

fn query_request_schema() -> serde_json::Value {
    json!({
        "statement": {"type": "string"},
        "parameters": {"type": "object"},
        "query": {"type": "string"},
        "limit": {"type": "integer", "minimum": 1, "maximum": 1000, "default": DEFAULT_QUERY_LIMIT},
    })
}

fn architecture_queries_request_schema() -> serde_json::Value {
    json!({
        "group": {"type": "string"},
    })
}

fn syntax_request_schema() -> serde_json::Value {
    json!({
        "language": {"type": "string", "enum": supported_syntax_languages()},
    })
}

pub(super) fn dispatch_operation(
    request: &OperationRequest,
    operation: &RegisteredOperation,
    runtime: Option<&RepoRuntime>,
) -> Result<OperationResponse, ApiError> {
    (operation.handler)(request, runtime)
}
