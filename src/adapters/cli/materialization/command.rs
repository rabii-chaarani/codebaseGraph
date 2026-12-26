use crate::adapters::cli::output::write_api_response;
use crate::adapters::cli::{
    format::materialize_help,
    materialization_input::{materialize_request, MaterializeOptions},
};
use crate::api::{CodebaseGraphApi, OperationRequest, OutputFormat};
use std::io::Write;

pub(in crate::adapters::cli) fn run_materialize<W: Write>(
    args: &[String],
    stdout: &mut W,
) -> Result<(), String> {
    let options = MaterializeOptions::parse(args)?;
    if options.help {
        writeln!(stdout, "{}", materialize_help()).map_err(|error| error.to_string())?;
        return Ok(());
    }
    let api = CodebaseGraphApi::new();
    let request = materialize_request(&options, OutputFormat::Typed);
    let response = api
        .execute_operation(&OperationRequest::Materialize(request))
        .map_err(|error| error.message)?;
    write_api_response(stdout, &response.payload, true, true)
}

mod plan;
pub(in crate::adapters::cli) use plan::run_plan;
