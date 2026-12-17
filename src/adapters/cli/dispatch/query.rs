use super::super::{format::graph::graph_query_help, graph::GraphQueryOptions};
use super::execute_api_request;
use super::response::*;
use crate::api::{OperationRequest, QueryRequest};
use std::io::Write;
pub(super) fn run_graph_query<W: Write>(args: &[String], stdout: &mut W) -> Result<(), String> {
    let options = GraphQueryOptions::parse(args)?;
    if options.help {
        writeln!(stdout, "{}", graph_query_help()).map_err(|error| error.to_string())?;
        return Ok(());
    }
    let response = execute_api_request(OperationRequest::Query(QueryRequest {
        repo: repo_selector_from_options(
            options.repo_root,
            options.config,
            options.db,
            options.manifest,
        ),
        statement: options.statement,
        parameters: serde_json::Value::Object(options.parameters),
        limit: options.limit,
        output_format: output_format(options.json),
    }))?;
    write_api_response(stdout, &response.payload, &options.json, false)
}
