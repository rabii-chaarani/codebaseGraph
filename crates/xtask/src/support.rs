mod capture;
mod environment;
mod files;
#[cfg(test)]
mod tests;
mod walk;

pub(crate) use capture::{run_capture_in, run_capture_in_with_env, run_checked_in};
pub(crate) use environment::smoke_command;
pub(crate) use files::{copy_file, sha256_file};
pub(crate) use walk::{all_files_under, files_under};

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::SystemTime;
use std::time::UNIX_EPOCH;
pub(crate) fn run_command(command: &mut Command, description: &str) -> Result<(), String> {
    let status = command
        .status()
        .map_err(|error| format!("failed to run {description}: {error}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("{description} failed with status {status}"))
    }
}

pub(crate) fn unique_temp_dir(prefix: &str) -> Result<PathBuf, String> {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| error.to_string())?
        .as_nanos();
    let path = env::temp_dir().join(format!("{prefix}_{nanos}"));
    fs::create_dir_all(&path).map_err(|error| error.to_string())?;
    Ok(path)
}

pub(crate) fn smoke_executable(path: &std::path::Path) -> Result<PathBuf, String> {
    if !path.exists() {
        return Err(format!("binary does not exist: {}", path.display()));
    }
    path.canonicalize()
        .map_err(|error| format!("failed to resolve binary {}: {error}", path.display()))
}
