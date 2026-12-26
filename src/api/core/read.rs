use crate::api::context::RepoRuntime;
use crate::api::contracts::{
    ApiError, ContextRequest, OperationResponse, QueryRequest, SearchRequest,
};
use crate::api::graph_read::{
    execute_graph_context, execute_graph_search, execute_read_only_query,
    validate_read_only_statement, GraphSearchRequest,
};
use serde_json::json;

mod search;
pub(super) use search::*;
mod context;
pub(super) use context::*;
mod query;
pub(super) use query::*;
#[cfg(test)]
#[test]
fn query_results_keep_truncation_status() {
    let data = query::payload("RETURN 1", vec![vec![json!(1)]], true);
    assert_eq!(data["row_count"], 1);
    assert_eq!(data["truncated"], true);
}
