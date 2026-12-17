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
    let response = execute_api_request(OperationRequest::Context(ContextRequest {
        repo: repo_selector_from_options(
            options.search.repo_root,
            options.search.config,
            options.search.db,
            options.search.manifest,
        ),
        query: optional_query(options.search.query),
        layer: options.search.layer,
        profile: options.search.profile,
        limit: options.search.limit,
        budget: options.search.budget,
        context_limit: options.search.context_limit,
        max_depth: options.search.max_depth,
        detail: options.search.detail,
        node_id: options.node_id,
        node_type: options.node_type,
        output_format: output_format(options.search.output.format == "json"),
    }))?;
    write_metadata(stdout, &response.payload, &options.search.output)
}
pub(super) fn optional_query(query: String) -> Option<String> {
    (!query.trim().is_empty()).then_some(query)
}
