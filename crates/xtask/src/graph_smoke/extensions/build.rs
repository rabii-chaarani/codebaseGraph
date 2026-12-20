use super::*;
pub(super) fn run(executable: &Path, fixture: &Path) -> Result<(), String> {
    let (sample, database) = sample_paths(fixture);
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
    Ok(())
}
