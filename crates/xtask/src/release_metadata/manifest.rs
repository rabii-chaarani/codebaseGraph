use std::{fs, path::Path};

pub(crate) fn cargo_version(manifest: &Path) -> Result<String, String> {
    let cargo = fs::read_to_string(manifest).map_err(|error| error.to_string())?;
    cargo
        .lines()
        .find_map(|line| line.trim().strip_prefix("version = "))
        .map(|value| value.trim_matches('"').to_owned())
        .ok_or_else(|| format!("{} does not contain package version", manifest.display()))
}

pub(crate) fn dependency_version(manifest: &Path, dependency: &str) -> Result<String, String> {
    let cargo = fs::read_to_string(manifest).map_err(|error| error.to_string())?;
    dependency_in(&cargo, dependency)
        .map(str::to_owned)
        .ok_or_else(|| {
            format!(
                "{} does not contain dependency version for {}",
                manifest.display(),
                dependency
            )
        })
}

pub(super) fn dependency_in<'a>(cargo: &'a str, dependency: &str) -> Option<&'a str> {
    let prefix = format!("{dependency} =");
    cargo
        .lines()
        .map(str::trim)
        .filter(|line| line.starts_with(&prefix))
        .find_map(|line| {
            let (_, value) = line.split_once("version = ")?;
            let (_, quoted) = value.split_once('"')?;
            let (version, _) = quoted.split_once('"')?;
            Some(version)
        })
}
