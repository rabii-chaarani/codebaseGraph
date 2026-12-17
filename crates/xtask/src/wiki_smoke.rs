mod version;
use crate::support::run_capture_in;
use crate::support::run_capture_in_with_env;
use crate::support::run_checked_in;
use serde_json::Value;
use std::fs;
use std::path::Path;

mod cli;
mod fixture;
mod mcp;
mod preview;
#[cfg(test)]
mod tests;
pub(crate) fn smoke_wiki_artifact(executable: &Path) -> Result<(), String> {
    if !executable.exists() {
        return Err(format!("binary does not exist: {}", executable.display()));
    }
    let executable = executable.canonicalize().map_err(|error| {
        format!(
            "failed to resolve wiki binary {}: {error}",
            executable.display()
        )
    })?;

    let temp = fixture::create()?;
    let bundle = temp.join("bundle");
    let site = temp.join("site");
    let repo_root = temp.join("repo");
    cli::run(&executable, &temp, &bundle, &site)?;
    install::run(&executable, &repo_root, &temp)?;
    if !site.join("index.html").is_file() {
        return Err("wiki artifact smoke did not generate index.html".to_string());
    }
    preview::run(&executable, &bundle, &temp)?;
    mcp::run(&executable, &bundle, &temp)
}
mod install;
