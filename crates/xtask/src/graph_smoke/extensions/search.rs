use super::*;
pub(super) fn run(executable: &Path, fixture: &Path) -> Result<Vec<u8>, String> {
    let sample = fixture.join("sample");
    let database = fixture.join("extension-smoke.ldb");
    let manifest = fixture.join("extension-manifest.json");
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
    Ok(search.stdout)
}
