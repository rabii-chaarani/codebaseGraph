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

    run_checked_in(&executable, ["--help"], &temp)?;
    let schema = run_capture_in(&executable, ["schema", "--json"], &temp)?;
    serde_json::from_slice::<Value>(&schema.stdout)
        .map_err(|error| format!("schema did not emit JSON: {error}"))?;
    run_checked_in(
        &executable,
        [
            "install",
            "--repo-root",
            temp.join("sample").to_str().ok_or("invalid temp path")?,
            "--mcp-client",
            "none",
            "--instructions-target",
            "skip",
            "--dry-run",
            "--json",
        ],
        &temp,
    )?;
    run_checked_in(
        &executable,
        [
            "install",
            "--repo-root",
            temp.join("sample").to_str().ok_or("invalid temp path")?,
            "--mcp-client",
            "none",
            "--instructions-target",
            "skip",
            "--json",
        ],
        &temp,
    )?;
    run_checked_in(
        &executable,
        [
            "check-health",
            "--repo-root",
            temp.join("sample").to_str().ok_or("invalid temp path")?,
            "--json",
        ],
        &temp,
    )?;
    run_checked_in(
        &executable,
        [
            "codebase-search",
            "helper",
            "--repo-root",
            temp.join("sample").to_str().ok_or("invalid temp path")?,
            "--no-refresh",
        ],
        &temp,
    )?;
    if cfg!(target_os = "macos") {
        verify_bundled_extension_smoke(&executable, &temp)?;
    }
    smoke_mcp_stdio(&executable, &temp.join("sample"), &temp)?;
    Ok(())
}

fn verify_bundled_extension_smoke(executable: &Path, fixture: &Path) -> Result<(), String> {
    let sample = fixture.join("sample");
    let database = fixture.join("extension-smoke.ldb");
    let manifest = fixture.join("extension-manifest.json");
    run_checked_in(
        executable,
        [
            "build",
            "--repo-root",
            sample.to_str().ok_or("invalid sample path")?,
            "--db",
            database.to_str().ok_or("invalid database path")?,
            "--manifest",
            manifest.to_str().ok_or("invalid manifest path")?,
            "--no-git",
            "--json",
        ],
        fixture,
    )?;
    let search = run_capture_in(
        executable,
        [
            "codebase-search",
            "helper",
            "--repo-root",
            sample.to_str().ok_or("invalid sample path")?,
            "--db",
            database.to_str().ok_or("invalid database path")?,
            "--manifest",
            manifest.to_str().ok_or("invalid manifest path")?,
            "--no-refresh",
            "--json",
        ],
        fixture,
    )?;
    let search: Value =
        serde_json::from_slice(&search.stdout).map_err(|error| error.to_string())?;
    if search["results"].as_array().is_none_or(Vec::is_empty) {
        return Err("installed graph search did not find the smoke fixture".into());
    }

    // A legacy manifest selects Ladybug FTS rather than the current sidecar backend.
    let mut legacy: Value =
        serde_json::from_slice(&fs::read(&manifest).map_err(|error| error.to_string())?)
            .map_err(|error| error.to_string())?;
    legacy["search_backend"] = Value::Null;
    let legacy_manifest = fixture.join("legacy-extension-manifest.json");
    fs::write(
        &legacy_manifest,
        serde_json::to_vec(&legacy).map_err(|error| error.to_string())?,
    )
    .map_err(|error| error.to_string())?;
    run_checked_in(
        executable,
        [
            "codebase-search",
            "helper",
            "--repo-root",
            sample.to_str().ok_or("invalid sample path")?,
            "--db",
            database.to_str().ok_or("invalid database path")?,
            "--manifest",
            legacy_manifest
                .to_str()
                .ok_or("invalid legacy manifest path")?,
            "--no-refresh",
            "--json",
        ],
        fixture,
    )?;
    let cache = fixture.join("smoke-home/.lbdb/extension/0.19.0/osx_arm64");
    for (extension, digest) in [
        (
            "json",
            "e6482a025de31d662ee4b32a39c991706b8cc3c2ec49673ef5d8ce45cc23ce7a",
        ),
        (
            "fts",
            "83ae4be9fa718577ca971f27ff890b3aea5789c9dd908784e28f52917febbfdb",
        ),
    ] {
        let path = cache
            .join(extension)
            .join(format!("lib{extension}.lbug_extension"));
        if sha256_file(&path)? != digest {
            return Err(format!(
                "installed smoke did not seed the official {extension} bytes"
            ));
        }
    }
    Ok(())
}
