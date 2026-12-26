use super::*;
use crate::adapters::cli::format::plan_help;
pub(in crate::adapters::cli) fn run_plan<W: Write>(
    args: &[String],
    stdout: &mut W,
) -> Result<(), String> {
    let options = MaterializeOptions::parse_with_command(args, "plan")?;
    if options.help {
        writeln!(stdout, "{}", plan_help()).map_err(|error| error.to_string())?;
        return Ok(());
    }
    let api = CodebaseGraphApi::new();
    let request = materialize_request(
        &options,
        if options.json_output {
            OutputFormat::Typed
        } else {
            OutputFormat::Block
        },
    );
    let response = api
        .execute_operation(&OperationRequest::Plan(request))
        .map_err(|error| error.message)?;
    write_api_response(stdout, &response.payload, options.json_output, true)
}
