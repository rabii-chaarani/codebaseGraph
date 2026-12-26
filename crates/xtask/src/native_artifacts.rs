mod build;
#[cfg(test)]
mod tests;
mod validation;
use crate::args::parse_options;
use crate::args::required_option;
use crate::args::validate_commit_sha;
use crate::release_metadata::release_version_from_tag;
pub(crate) use build::native_artifact;
use serde::Deserialize;
use serde::Serialize;
use std::path::Path;
pub(crate) use validation::validate_native_artifact_set;

#[derive(Debug, Deserialize, Serialize)]
pub(crate) struct NativeProvenance {
    pub(crate) schema_version: u32,
    pub(crate) commit_sha: String,
    pub(crate) version: String,
    pub(crate) target: String,
    pub(crate) archive: String,
    pub(crate) archive_sha256: String,
}

pub(crate) fn validate_native_artifacts(args: Vec<String>) -> Result<(), String> {
    let options = parse_options(&args, &["--input", "--tag", "--commit-sha"])?;
    let input = Path::new(required_option(&options, "--input")?);
    let tag = required_option(&options, "--tag")?;
    let commit_sha = required_option(&options, "--commit-sha")?;
    validate_commit_sha(commit_sha)?;
    let version = release_version_from_tag(tag)?;
    validate_native_artifact_set(input, &version, commit_sha)
}
