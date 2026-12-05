use crate::ci;
use std::fs;
use std::path::Path;

pub(crate) const CRATES_IO_PACKAGE_LIMIT_BYTES: u64 = 10 * 1024 * 1024;

pub(crate) fn verify_crate_size(archive: &Path) -> Result<(), String> {
    let bytes = fs::metadata(archive)
        .map_err(|error| {
            format!(
                "failed to read crate package {}: {error}",
                archive.display()
            )
        })?
        .len();
    validate_crate_size(bytes)?;
    println!("crate package size verified: {bytes} bytes <= {CRATES_IO_PACKAGE_LIMIT_BYTES} bytes");
    Ok(())
}

pub(crate) fn validate_crate_size(bytes: u64) -> Result<(), String> {
    if bytes <= CRATES_IO_PACKAGE_LIMIT_BYTES {
        Ok(())
    } else {
        Err(format!(
            "crate package is {bytes} bytes, exceeding the crates.io limit of {CRATES_IO_PACKAGE_LIMIT_BYTES} bytes"
        ))
    }
}

pub(crate) fn release_version() -> Result<String, String> {
    let root = cargo_version(Path::new("Cargo.toml"))?;
    let wiki = cargo_version(Path::new("crates/k-wiki/Cargo.toml"))?;
    let dependency = dependency_version(Path::new("crates/k-wiki/Cargo.toml"), "codebase-graph")?;
    if root != wiki || root != dependency {
        return Err(format!(
            "release versions are not aligned: root={root}, k-wiki={wiki}, dependency={dependency}"
        ));
    }
    Ok(root)
}

pub(crate) fn release_version_from_tag(tag: &str) -> Result<String, String> {
    ci::validate_release_tag(tag)
}

pub(crate) fn verify_release_version(tag: &str) -> Result<(), String> {
    let expected = ci::validate_release_tag(tag)?;
    let candidate = ci::validate_release_candidate(Path::new("."), Some(&expected))?;
    println!("{}", candidate.version);
    Ok(())
}

pub(crate) fn cargo_version(manifest: &Path) -> Result<String, String> {
    let cargo = fs::read_to_string(manifest).map_err(|error| error.to_string())?;
    for line in cargo.lines() {
        let line = line.trim();
        if let Some(value) = line.strip_prefix("version = ") {
            return Ok(value.trim_matches('"').to_string());
        }
    }
    Err(format!(
        "{} does not contain package version",
        manifest.display()
    ))
}

pub(crate) fn dependency_version(manifest: &Path, dependency: &str) -> Result<String, String> {
    let cargo = fs::read_to_string(manifest).map_err(|error| error.to_string())?;
    for line in cargo.lines() {
        let line = line.trim();
        if line.starts_with(&format!("{dependency} =")) {
            if let Some(version_index) = line.find("version = ") {
                let value = &line[(version_index + "version = ".len())..];
                if let Some(first_quote) = value.find('"') {
                    let rest = &value[(first_quote + 1)..];
                    if let Some(end_quote) = rest.find('"') {
                        return Ok(rest[..end_quote].to_string());
                    }
                }
            }
        }
    }
    Err(format!(
        "{} does not contain dependency version for {}",
        manifest.display(),
        dependency
    ))
}
