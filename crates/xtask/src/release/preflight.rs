mod input;
use super::{archive, registry::query_registry_version_with, report};
use std::{fs, path::Path};

pub(super) fn package_preflight_with(
    args: &[String],
    curl: &Path,
    cargo_executable: &Path,
) -> Result<(), String> {
    let input::Input {
        source_dir,
        source_sha,
        tag,
        version,
        output_path,
    } = input::parse(args)?;
    crate::ci::verify_checkout(&source_dir, &source_sha)?;
    super::checkout::verify_candidate_version(&source_dir, &version)?;
    let registry = query_registry_version_with(curl, &version)?;

    let (bytes, crate_sha256) = package(cargo_executable, &source_dir, &version, registry)?;
    crate::ci::verify_checkout(&source_dir, &source_sha)?;
    let report = report::build(source_sha, version, tag, registry, bytes, crate_sha256);
    report::write(&output_path, &report)
}

fn package(
    cargo_executable: &Path,
    source_dir: &Path,
    version: &str,
    registry: bool,
) -> Result<(u64, String), String> {
    let temp = crate::unique_temp_dir("release_package_preflight")?;
    if !temp.is_absolute() {
        let _ = fs::remove_dir_all(&temp);
        return Err("fresh package target directory must be absolute".to_string());
    }
    let result = archive::verify(
        cargo_executable,
        source_dir,
        &temp.join("target"),
        version,
        registry,
    );
    let _ = fs::remove_dir_all(&temp);
    result
}
