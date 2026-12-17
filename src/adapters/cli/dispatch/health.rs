use super::super::{format::graph::graph_health_help, graph::HealthOptions};
use super::execute_api_request;
use super::response::*;
use crate::api::{HealthRequest, OperationRequest};
use std::io::Write;
pub(super) fn run_graph_health<W: Write>(args: &[String], stdout: &mut W) -> Result<(), String> {
    let options = HealthOptions::parse(args)?;
    if options.help {
        writeln!(stdout, "{}", graph_health_help()).map_err(|error| error.to_string())?;
        return Ok(());
    }
    let response = execute_api_request(OperationRequest::Health(HealthRequest {
        confirm_legacy_quiescence: options.confirm_legacy_quiescence,
        repo: repo_selector_from_options(
            options.repo_root,
            options.config,
            options.db,
            options.manifest,
        ),
        refresh_status: None,
        output_format: output_format(options.json),
    }))?;
    write_api_response(stdout, &response.payload, &options.json, false)
}
