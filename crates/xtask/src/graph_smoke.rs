use crate::support::run_capture_in;
use crate::support::run_checked_in;
use crate::support::unique_temp_dir;
use serde_json::Value;
use std::fs;
use std::path::Path;

mod mcp;
mod transport;
pub(crate) use mcp::validate_mcp_smoke_output;
use transport::smoke_mcp_stdio;
#[cfg(test)]
mod tests;
pub(crate) fn smoke_artifact(executable: &Path) -> Result<(), String> {
    let executable = crate::support::smoke_executable(executable)?;
    let temp = unique_temp_dir("codebase_graph_smoke")?;
    fs::create_dir_all(temp.join("sample")).map_err(|error| error.to_string())?;
    fs::write(
        temp.join("sample/service.py"),
        "def helper():\n    return 1\n",
    )
    .map_err(|error| error.to_string())?;

    cli::check(&executable, &temp)?;
    smoke_mcp_stdio(&executable, &temp.join("sample"), &temp)?;
    if temp
        .join("smoke-home/.lbdb")
        .try_exists()
        .map_err(|e| e.to_string())?
    {
        return Err("installed graph created a retired database extension cache".into());
    }
    Ok(())
}

mod cli;
