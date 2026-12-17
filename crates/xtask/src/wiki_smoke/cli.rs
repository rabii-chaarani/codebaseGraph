use super::version::assert_version_surface;
use super::*;
pub(super) fn run(
    executable: &Path,
    temp: &Path,
    bundle: &Path,
    site: &Path,
) -> Result<(), String> {
    let bundle_text = bundle.to_str().ok_or("invalid bundle path")?;
    let site_text = site.to_str().ok_or("invalid site path")?;
    assert_version_surface(executable, Path::new("crates/k-wiki/Cargo.toml"), temp)?;
    run_checked_in(executable, ["--help"], temp)?;
    run_checked_in(executable, ["validate", bundle_text, "--json"], temp)?;
    run_checked_in(executable, ["build", bundle_text, "--out", site_text], temp)
}
