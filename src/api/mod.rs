//! Stable, transport-neutral entry point for codebase graph operations.
//!
//! Embedded clients construct an [`OperationRequest`] and submit it through
//! [`CodebaseGraphApi::execute_operation`]. The same facade is used by the CLI
//! and MCP adapters, so validation, runtime selection, errors, and presentation
//! remain consistent across surfaces.

pub mod catalog;
pub mod context;
pub mod contracts;
pub mod core;
mod execution_context;
pub mod facade;
pub(crate) mod graph_read;
mod json_file;
pub mod lifecycle;
mod materialization;
#[cfg(all(test, debug_assertions))]
pub(crate) use materialization::build_request as build_materialization_request_for_test;
mod normalization;
pub mod presenter;
mod refresh;

pub use crate::parser::tree_sitter::named::{parse_named_tree, MissingToken, NamedNode, NamedTree};
pub use crate::tree_codec::{DecodedTree, TreeArtifact, TreeCodec};
pub use contracts::{
    ApiError, ContextRequest, HealthRequest, MaterializationRequest, McpInstallRequest,
    OperationInvocation, OperationRequest, OperationResponse, OutputFormat, QueryRequest,
    RefreshBackend, RefreshLoopConfig, RefreshRequest, RefreshWatchConfig, RefreshWatchObserver,
    RefreshWatchSummary, RepoSelector, RepositoryLifecycleRequest, SearchRequest,
};
pub use core::OperationDescriptor;
pub(crate) use execution_context::{
    peer_disconnected, shared_read, ExecutionContext, MAX_HOOK_TIMEOUT,
};
pub(crate) use facade::CoordinatorCodebaseGraphApi;
pub use facade::{CodebaseGraphApi, OperationExecutor};
pub use lifecycle::{
    inspect_mcp_server, install_mcp_server, mcp_harness_capabilities, remove_mcp_server,
    rename_mcp_server, resolve_mcp_target, supported_mcp_clients, McpClientInstallOptions,
    McpClientRemovalOptions, McpClientRenameOptions, McpExistingEntryPolicy,
    McpHarnessCapabilities, McpInstallMode, McpServerDescriptor, McpServerRegistration,
    McpTargetLocality, ResolvedMcpTarget,
};
pub(crate) use materialization::{
    execute_candidate_materialization, execute_materialization, idle_refresh, read_manifest,
    MaterializeOptions, NativeVerifiedGeneration,
};
pub(crate) use refresh::{
    RefreshCancellation, RefreshConfigOverrides, RefreshRuntime, RefreshServiceConfig, RefreshState,
};

#[cfg(test)]
pub(crate) use refresh::{
    apply_watch_message, collect_poll_batch, collect_watch_batch, probe_native_watcher,
    watch_file_snapshot, watch_snapshot_diff, WatchChangeBatch, WatchEventFilter, WatchMessage,
};

#[cfg(test)]
#[path = "tests/boundary.rs"]
mod boundary_tests;
pub(crate) mod cancel;

#[cfg(test)]
#[path = "../../tests/support/storage_maintenance/request.rs"]
pub(crate) mod test_request;
pub use crate::execution::syntax::refresh_syntax;
pub use crate::parser::tree_sitter::pattern::QueryCacheStats;
pub use crate::storage::syntax::{SyntaxInput, SyntaxRefresh, SyntaxSnapshot};
pub use graph_read::native::{
    QueryIssue, SyntaxCapture, SyntaxMatch, SyntaxQuery, SyntaxQueryResults, SyntaxQuerySession,
};
pub use graph_read::offline::{
    syntax_context, syntax_enclosing, syntax_search, SyntaxHit, SyntaxNodeId, SyntaxRelation,
    SyntaxResults, SyntaxSearch,
};
pub(crate) mod syntax;
pub use syntax::{syntax_fingerprint, syntax_v6};
