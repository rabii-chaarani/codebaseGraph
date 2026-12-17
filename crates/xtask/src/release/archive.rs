mod cargo;
use std::{fs, path::Path, process::Output};

pub(super) fn verify(
    cargo_executable: &Path,
    source_dir: &Path,
    target_dir: &Path,
    version: &str,
    registry: bool,
) -> Result<(u64, String), String> {
    let output = cargo::run(cargo_executable, source_dir, target_dir, registry)?;
    let package_dir = target_dir.join("package");
    let archive_name = format!("codebase-graph-{version}.crate");
    let archive = package_dir.join(&archive_name);
    if !registry {
        let staged = package_dir.join("tmp-crate").join(&archive_name);
        fs::rename(&staged, &archive).map_err(|error| {
                format!(
                    "could not normalize verified Cargo archive {}: {error}; status {}\nstdout:\n{}\nstderr:\n{}",
                    staged.display(),
                    output.status,
                    String::from_utf8_lossy(&output.stdout),
                    String::from_utf8_lossy(&output.stderr)
                )
            })?;
    }
    measure(&archive, &output)
}

fn measure(archive: &Path, output: &Output) -> Result<(u64, String), String> {
    let bytes = fs::metadata(archive)
            .map_err(|error| {
                format!(
                    "expected Cargo archive {} is unavailable: {error}; status {}\nstdout:\n{}\nstderr:\n{}",
                    archive.display(),
                    output.status,
                    String::from_utf8_lossy(&output.stdout),
                    String::from_utf8_lossy(&output.stderr)
                )
            })?
            .len();
    crate::validate_crate_size(bytes)?;
    let crate_sha256 = crate::sha256_file(archive)?;
    Ok((bytes, crate_sha256))
}
