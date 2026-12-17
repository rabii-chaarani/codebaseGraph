use std::{collections::BTreeMap, sync::OnceLock};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use super::WikiOperationRequest;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum OperationSurface {
    Rust,
    Cli,
    Http,
    Mcp,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AccessMode {
    Read,
    Write,
}

#[derive(Clone, Debug)]
pub struct OperationDescriptor {
    pub id: &'static str,
    pub summary: &'static str,
    pub surfaces: &'static [OperationSurface],
    pub access: AccessMode,
    pub mcp_tool_name: Option<&'static str>,
    pub mcp_display_name: Option<&'static str>,
    pub mcp_order: Option<u8>,
    pub request_schema: fn() -> Value,
}

const ALL_SURFACES: &[OperationSurface] = &[
    OperationSurface::Rust,
    OperationSurface::Cli,
    OperationSurface::Http,
    OperationSurface::Mcp,
];
const RUST_CLI_HTTP: &[OperationSurface] = &[
    OperationSurface::Rust,
    OperationSurface::Cli,
    OperationSurface::Http,
];
const RUST_HTTP_MCP: &[OperationSurface] = &[
    OperationSurface::Rust,
    OperationSurface::Http,
    OperationSurface::Mcp,
];

pub fn operation_descriptors() -> &'static BTreeMap<&'static str, OperationDescriptor> {
    static REGISTRY: OnceLock<BTreeMap<&'static str, OperationDescriptor>> = OnceLock::new();
    REGISTRY.get_or_init(build_registry)
}

pub fn operation_descriptor(id: &str) -> Option<&'static OperationDescriptor> {
    operation_descriptors().get(id)
}

pub fn mcp_operation_descriptors() -> Vec<&'static OperationDescriptor> {
    let mut descriptors = operation_descriptors()
        .values()
        .filter(|descriptor| descriptor.mcp_order.is_some())
        .collect::<Vec<_>>();
    descriptors.sort_by_key(|descriptor| descriptor.mcp_order);
    descriptors
}

pub fn mcp_operation_descriptor(tool_name: &str) -> Option<&'static OperationDescriptor> {
    mcp_operation_descriptors()
        .into_iter()
        .find(|descriptor| descriptor.mcp_tool_name == Some(tool_name))
}

mod memory;
mod queries;
mod schemas;
use memory::*;
use queries::*;
use schemas::*;
#[cfg(test)]
mod tests;

// Bind every request variant to one descriptor. The exhaustive match keeps
// new request variants from silently missing an operation ID.
macro_rules! operations {
    ($($variant:ident => ($id:literal, $summary:literal, $surfaces:expr,
                          $access:expr, $tool:expr, $schema:ident,)),+ $(,)?) => {
        pub fn operation_id(request: &WikiOperationRequest) -> &'static str {
            match request {
                $(WikiOperationRequest::$variant(_) => $id,)+
            }
        }

        fn build_registry() -> BTreeMap<&'static str, OperationDescriptor> {
            let descriptors = [
                $(descriptor($id, $summary, $surfaces, $access, $tool, $schema),)+
            ];
            index(descriptors)
        }
    };
}
operations! {
    Health => (
        "health",
        "Inspect wiki availability.",
        RUST_CLI_HTTP,
        AccessMode::Read,
        None,
        empty_schema,
    ),
    ValidateBundle => (
        "validate_bundle",
        "Validate one OKF bundle.",
        ALL_SURFACES,
        AccessMode::Read,
        Some(mcp("wiki_validate", "Validate Bundle", 14)),
        validate_bundle_schema,
    ),
    CheckLinks => (
        "check_links",
        "Check links in one OKF bundle.",
        ALL_SURFACES,
        AccessMode::Read,
        Some(mcp("wiki_check_links", "Check Links", 15)),
        check_links_schema,
    ),
    CreateBundle => (
        "create_bundle",
        "Create a conformant OKF bundle.",
        ALL_SURFACES,
        AccessMode::Write,
        Some(mcp("wiki_create_bundle", "Create Bundle", 9)),
        create_bundle_schema,
    ),
    CreatePage => (
        "create_page",
        "Create a concept page.",
        ALL_SURFACES,
        AccessMode::Write,
        Some(mcp("wiki_create_page", "Create Page", 10)),
        create_page_schema,
    ),
    PopulatePage => (
        "populate_page",
        "Populate a concept page.",
        ALL_SURFACES,
        AccessMode::Write,
        Some(mcp("wiki_populate_page", "Populate Page", 11)),
        populate_page_schema,
    ),
    RecordMemory => (
        "record_memory",
        "Record repository memory as a candidate.",
        RUST_HTTP_MCP,
        AccessMode::Write,
        Some(mcp("wiki_memory_record", "Record Memory", 12)),
        record_memory_schema,
    ),
    RecallMemory => (
        "recall_memory",
        "Recall active repository memory.",
        RUST_HTTP_MCP,
        AccessMode::Read,
        Some(mcp("wiki_memory_recall", "Recall Memory", 8)),
        recall_memory_schema,
    ),
    TransitionMemory => (
        "transition_memory",
        "Transition repository memory through its governed lifecycle.",
        RUST_HTTP_MCP,
        AccessMode::Write,
        Some(mcp("wiki_memory_transition", "Transition Memory", 13)),
        transition_memory_schema,
    ),
    BuildProjection => (
        "build_projection",
        "Compile normalized wiki projections.",
        RUST_CLI_HTTP,
        AccessMode::Write,
        None,
        build_projection_schema,
    ),
    ListBundles => (
        "list_bundles",
        "List configured OKF bundles.",
        ALL_SURFACES,
        AccessMode::Read,
        Some(mcp("wiki_list_bundles", "List Bundles", 0)),
        list_bundles_schema,
    ),
    GetDirectory => (
        "get_directory",
        "List a wiki directory.",
        ALL_SURFACES,
        AccessMode::Read,
        Some(mcp("wiki_list_directory", "List Directory", 1)),
        directory_schema,
    ),
    GetConcept => (
        "get_concept",
        "Read one concept.",
        ALL_SURFACES,
        AccessMode::Read,
        Some(mcp("wiki_get_concept", "Get Concept", 2)),
        concept_schema,
    ),
    SearchConcepts => (
        "search_concepts",
        "Search normalized concepts.",
        ALL_SURFACES,
        AccessMode::Read,
        Some(mcp("wiki_search_concepts", "Search Concepts", 3)),
        search_schema,
    ),
    GetBacklinks => (
        "get_backlinks",
        "Read incoming concept links.",
        ALL_SURFACES,
        AccessMode::Read,
        Some(mcp("wiki_get_backlinks", "Get Backlinks", 4)),
        concept_schema,
    ),
    GetNeighborhood => (
        "get_neighborhood",
        "Read a bounded concept neighborhood.",
        ALL_SURFACES,
        AccessMode::Read,
        Some(mcp("wiki_get_neighborhood", "Get Neighborhood", 5)),
        neighborhood_schema,
    ),
    GetDiagnostics => (
        "get_diagnostics",
        "Read bundle diagnostics.",
        ALL_SURFACES,
        AccessMode::Read,
        Some(mcp("wiki_get_diagnostics", "Get Diagnostics", 6)),
        diagnostics_schema,
    ),
    GetRecentChanges => (
        "get_recent_changes",
        "Read scoped recent changes.",
        ALL_SURFACES,
        AccessMode::Read,
        Some(mcp("wiki_get_recent_changes", "Get Recent Changes", 7)),
        recent_changes_schema,
    ),
    RenderSite => (
        "render_site",
        "Render a static wiki site.",
        RUST_CLI_HTTP,
        AccessMode::Write,
        None,
        render_site_schema,
    ),
    BuildSite => (
        "build_site",
        "Build a static site from one OKF bundle.",
        ALL_SURFACES,
        AccessMode::Write,
        Some(mcp("wiki_build", "Build Site", 16)),
        build_site_schema,
    ),
}
#[derive(Clone, Copy)]
struct McpMetadata {
    tool: &'static str,
    display_name: &'static str,
    order: u8,
}

const fn mcp(tool: &'static str, display_name: &'static str, order: u8) -> McpMetadata {
    McpMetadata {
        tool,
        display_name,
        order,
    }
}

fn descriptor(
    id: &'static str,
    summary: &'static str,
    surfaces: &'static [OperationSurface],
    access: AccessMode,
    mcp: Option<McpMetadata>,
    request_schema: fn() -> Value,
) -> OperationDescriptor {
    OperationDescriptor {
        id,
        summary,
        surfaces,
        access,
        mcp_tool_name: mcp.map(|metadata| metadata.tool),
        mcp_display_name: mcp.map(|metadata| metadata.display_name),
        mcp_order: mcp.map(|metadata| metadata.order),
        request_schema,
    }
}

fn index(
    descriptors: impl IntoIterator<Item = OperationDescriptor>,
) -> BTreeMap<&'static str, OperationDescriptor> {
    let mut registry = BTreeMap::new();
    for item in descriptors {
        assert!(
            registry.insert(item.id, item).is_none(),
            "duplicate wiki operation id"
        );
    }
    registry
}
fn schema_with_properties(mut properties: Value, required: &[&str]) -> Value {
    if let Some(entries) = properties.as_object_mut() {
        entries.insert(
            "include_structured_content".to_string(),
            json!({"type": "boolean", "default": false}),
        );
    }
    json!({
        "type": "object",
        "properties": properties,
        "required": required,
        "additionalProperties": false
    })
}
