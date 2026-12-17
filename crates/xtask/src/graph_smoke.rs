use crate::support::run_capture_in;
use crate::support::run_checked_in;
use crate::support::sha256_file;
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
    if !executable.exists() {
        return Err(format!("binary does not exist: {}", executable.display()));
    }
    let executable = executable
        .canonicalize()
        .map_err(|error| error.to_string())?;
    let temp = unique_temp_dir("codebase_graph_smoke")?;
    fs::create_dir_all(temp.join("sample")).map_err(|error| error.to_string())?;
    fs::write(
        temp.join("sample/service.py"),
        "def helper():\n    return 1\n",
    )
    .map_err(|error| error.to_string())?;

    cli::check(&executable, &temp)?;
    if cfg!(target_os = "macos") {
        extensions::verify(&executable, &temp)?;
    }
    smoke_mcp_stdio(&executable, &temp.join("sample"), &temp)?;
    Ok(())
}

mod cli;
mod extensions;
