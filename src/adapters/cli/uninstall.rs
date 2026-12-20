use super::format::uninstall_help;
use crate::api::{CodebaseGraphApi, OperationRequest};
use std::{io::Write, path::PathBuf};

#[derive(Debug)]
pub(in crate::adapters::cli) struct UninstallOptions {
    repo_root: Option<PathBuf>,
    config: Option<PathBuf>,
    mcp_client: String,
    client_config_path: Option<PathBuf>,
    dry_run: bool,
    json: bool,
    help: bool,
}

mod parse;
mod request;
mod values;
pub(in crate::adapters::cli) fn run_uninstall<W: Write>(
    args: &[String],
    stdout: &mut W,
) -> Result<(), String> {
    let options = UninstallOptions::parse(args)?;
    if options.help {
        writeln!(stdout, "{}", uninstall_help()).map_err(|error| error.to_string())?;
        return Ok(());
    }
    let request = request::build(&options);
    let payload = CodebaseGraphApi::new()
        .execute_operation(&OperationRequest::Uninstall(request))
        .map_err(|error| error.message)?
        .payload;
    super::output::write_api_response(stdout, &payload, options.json, true)
}
