use super::super::MetadataDecision;
use serde::Serialize;
use std::io::Write;

#[derive(Debug, Serialize)]
struct CiModeOutput<'a> {
    schema_version: u32,
    mode: &'static str,
    reason_code: &'static str,
    base_sha: &'a str,
    head_sha: &'a str,
}

pub(super) fn write_decision(
    decision: MetadataDecision,
    base_sha: &str,
    head_sha: &str,
) -> Result<(), String> {
    let (mode, reason_code) = match decision {
        MetadataDecision::Eligible { .. } => ("lightweight", "metadata-only-version-bump"),
        MetadataDecision::Full { reason_code } => ("full", reason_code),
    };
    let output = CiModeOutput {
        schema_version: 1,
        mode,
        reason_code,
        base_sha,
        head_sha,
    };
    let stdout = std::io::stdout();
    let mut stdout = stdout.lock();
    serde_json::to_writer(&mut stdout, &output)
        .map_err(|error| format!("write ci-mode JSON: {error}"))?;
    stdout
        .write_all(b"\n")
        .map_err(|error| format!("write ci-mode output: {error}"))
}
