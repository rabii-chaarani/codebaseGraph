use super::super::{format::graph::graph_search_help, graph::GraphSearchOptions};
use super::execute_api_request;
use super::response::*;
use crate::api::{OperationRequest, SearchRequest};
use std::io::Write;
pub(super) fn run_graph_search<W: Write>(args: &[String], stdout: &mut W) -> Result<(), String> {
    let options = GraphSearchOptions::parse(args)?;
    if options.output.help {
        writeln!(stdout, "{}", graph_search_help()).map_err(|error| error.to_string())?;
        return Ok(());
    }
    let response = execute_api_request(OperationRequest::Search(SearchRequest {
        repo: repo_selector_from_options(
            options.repo_root,
            options.config,
            options.db,
            options.manifest,
        ),
        query: options.query,
        layer: options.layer,
        profile: options.profile,
        limit: options.limit,
        budget: options.budget,
        context_limit: options.context_limit,
        max_depth: options.max_depth,
        detail: options.detail,
        output_format: output_format(options.output.format == "json"),
    }))?;
    write_metadata(stdout, &response.payload, &options.output)
}
