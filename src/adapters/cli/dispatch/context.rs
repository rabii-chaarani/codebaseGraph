use super::super::{format::graph::graph_context_help, graph::GraphContextOptions};
use super::execute_api_request;
use super::response::*;
use crate::api::{ContextRequest, OperationRequest};
use std::io::Write;
pub(super) fn run_graph_context<W: Write>(args: &[String], stdout: &mut W) -> Result<(), String> {
    let options = GraphContextOptions::parse(args)?;
    if options.search.output.help {
        writeln!(stdout, "{}", graph_context_help()).map_err(|error| error.to_string())?;
        return Ok(());
    }
    let request = options.search.request;
    let response = execute_api_request(OperationRequest::Context(ContextRequest {
        repo: request.repo,
        query: optional_query(request.query),
        layer: request.layer,
        profile: request.profile,
        limit: request.limit,
        budget: request.budget,
        context_limit: request.context_limit,
        max_depth: request.max_depth,
        detail: request.detail,
        node_id: options.node_id,
        node_type: options.node_type,
        output_format: request.output_format,
    }))?;
    write_metadata(stdout, &response.payload, &options.search.output)
}
pub(super) fn optional_query(query: String) -> Option<String> {
    (!query.trim().is_empty()).then_some(query)
}
