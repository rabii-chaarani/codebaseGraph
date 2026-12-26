use super::super::{format::graph::graph_search_help, graph::GraphSearchOptions};
use super::execute_api_request;
use super::response::*;
use crate::api::OperationRequest;
use std::io::Write;
pub(super) fn run_graph_search<W: Write>(args: &[String], stdout: &mut W) -> Result<(), String> {
    let options = GraphSearchOptions::parse(args)?;
    if options.output.help {
        writeln!(stdout, "{}", graph_search_help()).map_err(|error| error.to_string())?;
        return Ok(());
    }
    let response = execute_api_request(OperationRequest::Search(options.request))?;
    write_metadata(stdout, &response.payload, &options.output)
}
