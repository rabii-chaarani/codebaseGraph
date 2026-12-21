use super::*;
mod build;
mod cache;
mod legacy;
mod search;
pub(super) fn verify(executable: &Path, fixture: &Path) -> Result<(), String> {
    build::run(executable, fixture)?;
    verify_results(&search::run(executable, fixture)?)?;
    legacy::run(executable, fixture)?;
    cache::check(fixture)
}
pub(super) fn verify_results(stdout: &[u8]) -> Result<(), String> {
    let search: Value = serde_json::from_slice(stdout).map_err(|error| error.to_string())?;
    if search["results"].as_array().is_none_or(Vec::is_empty) {
        return Err("installed graph search did not find the smoke fixture".into());
    }
    Ok(())
}

fn sample_paths(fixture: &Path) -> (std::path::PathBuf, std::path::PathBuf) {
    (fixture.join("sample"), fixture.join("extension-smoke.ldb"))
}
