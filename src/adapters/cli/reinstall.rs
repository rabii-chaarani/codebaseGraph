use super::{format::reinstall_help, watch::SetupOptions};
use crate::api::{CodebaseGraphApi, OperationRequest};
use std::io::Write;

pub(in crate::adapters::cli) fn run_reinstall<W: Write>(
    args: &[String],
    stdout: &mut W,
) -> Result<(), String> {
    let options = SetupOptions::parse_with_help(args, "reinstall", reinstall_help())?;
    if options.help {
        writeln!(stdout, "{}", reinstall_help()).map_err(|error| error.to_string())?;
        return Ok(());
    }
    let request = options.lifecycle_request("reinstall");
    let payload = CodebaseGraphApi::new()
        .execute_operation(&OperationRequest::Reinstall(request))
        .map_err(|error| error.message)?
        .payload;
    writeln!(
        stdout,
        "{}",
        serde_json::to_string_pretty(&payload).map_err(|error| error.to_string())?
    )
    .map_err(|error| error.to_string())?;
    Ok(())
}
