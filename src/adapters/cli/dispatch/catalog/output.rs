use super::*;
pub(super) fn run(
    options: MetadataOutputOptions,
    kind: &str,
    group: Option<String>,
    help: &str,
    stdout: &mut impl Write,
) -> Result<(), String> {
    if options.help {
        writeln!(stdout, "{help}").map_err(|error| error.to_string())?;
        return Ok(());
    }
    let response = execute_api_request(OperationRequest::Catalog {
        kind: kind.to_string(),
        group,
        output_format: output_format(options.format == "json"),
    })?;
    write_api_response(
        stdout,
        &response.payload,
        &options.format.eq("json"),
        options.pretty,
    )
}
