use std::{fs, path::Path};

#[derive(Debug, serde::Deserialize, serde::Serialize)]
pub(super) struct CratePreflightReport {
    pub(super) schema_version: u32,
    pub(super) source_sha: String,
    pub(super) version: String,
    pub(super) tag_name: String,
    pub(super) verification: String,
    pub(super) crate_bytes: u64,
    pub(super) crate_sha256: String,
}

pub(super) fn write(output_path: &Path, report: &CratePreflightReport) -> Result<(), String> {
    let tag = &report.tag_name;
    let bytes = report.crate_bytes;
    let json = serde_json::to_vec(report)
        .map_err(|error| format!("could not serialize crate preflight report: {error}"))?;
    fs::write(output_path, json)
        .map_err(|error| format!("could not write crate preflight report: {error}"))?;
    println!("crate package preflight passed for {tag} ({bytes} bytes)");
    Ok(())
}

pub(super) fn build(
    source_sha: String,
    version: String,
    tag: String,
    registry: bool,
    bytes: u64,
    crate_sha256: String,
) -> CratePreflightReport {
    CratePreflightReport {
        schema_version: 1,
        source_sha,
        version,
        tag_name: tag,
        verification: if registry {
            "package-already-published"
        } else {
            "publish-dry-run"
        }
        .to_string(),
        crate_bytes: bytes,
        crate_sha256,
    }
}
