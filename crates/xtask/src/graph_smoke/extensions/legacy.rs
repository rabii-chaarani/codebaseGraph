use super::*;
pub(super) fn run(executable: &Path, fixture: &Path) -> Result<(), String> {
    let sample = fixture.join("sample");
    let database = fixture.join("extension-smoke.ldb");
    let legacy_manifest = write_manifest(fixture)?;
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
    )
}

fn write_manifest(fixture: &Path) -> Result<std::path::PathBuf, String> {
    let manifest = fixture.join("extension-manifest.json");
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
    Ok(legacy_manifest)
}
