use super::*;
use crate::release_metadata::cargo_version;
pub(super) fn assert_version_surface(
    executable: &Path,
    manifest: &Path,
    fixture: &Path,
) -> Result<(), String> {
    let expected = cargo_version(manifest)?;
    let output = run_capture_in(executable, ["--version"], fixture)?;
    let stdout = String::from_utf8(output.stdout).map_err(|error| error.to_string())?;
    let actual = stdout.trim();
    let expected_line = format!("k-wiki {expected}");
    if actual != expected_line {
        return Err(format!(
            "unexpected version output: expected {expected_line:?}, got {actual:?}"
        ));
    }
    Ok(())
}
