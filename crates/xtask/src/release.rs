//! Immutable release metadata. GitHub authorization and mutations stay in the workflow.
use serde::Serialize;
use std::path::Path;
mod archive;
mod checkout;
use checkout::read_metadata;
mod destination;
mod preflight;
mod registry;
mod report;
use preflight::package_preflight_with;
#[cfg(all(test, unix))]
use report::CratePreflightReport;

#[cfg(all(test, unix))]
#[path = "release/tests/workflow/mod.rs"]
mod workflow_tests;

pub(super) fn package_preflight_command(args: Vec<String>) -> Result<(), String> {
    package_preflight_with(&args, Path::new("curl"), Path::new("cargo"))
}

#[derive(Debug, Serialize)]
struct ReleaseMetadata {
    source_sha: String,
    version: String,
    tag_name: String,
    notes: String,
}

pub(super) fn metadata_command(args: Vec<String>) -> Result<(), String> {
    let options = super::parse_options(&args, &["--source-sha", "--source-dir"])?;
    let sha = super::required_option(&options, "--source-sha")?;
    super::validate_commit_sha(sha)?;
    let root = Path::new(super::required_option(&options, "--source-dir")?);
    checkout::verify_head(root, sha)?;
    let metadata = read_metadata(root, sha)?;
    println!(
        "{}",
        serde_json::to_string(&metadata).map_err(|e| e.to_string())?
    );
    Ok(())
}

#[cfg(test)]
mod tests;
