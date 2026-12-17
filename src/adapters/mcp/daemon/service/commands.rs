use crate::adapters::mcp::daemon::START_TIMEOUT;
use std::path::Path;
pub(super) fn run_checked(program: &Path, args: &[&str]) -> Result<(), String> {
    let output = run_output_bounded(program, args, START_TIMEOUT)?;
    if output.status.success() {
        Ok(())
    } else {
        Err(command_failure(program, &output))
    }
}

mod lookup;
mod message;
mod wait;
pub(super) use lookup::*;
pub(in crate::adapters::mcp::daemon) use message::*;
pub(super) use wait::*;
