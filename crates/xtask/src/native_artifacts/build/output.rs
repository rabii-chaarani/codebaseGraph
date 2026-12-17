use crate::release_metadata::release_version;
use std::{fs, path::Path};

pub(super) fn prepare(output: &Path) -> Result<String, String> {
    let version = release_version()?;
    fs::create_dir_all(output).map_err(|error| {
        format!(
            "failed to create artifact output {}: {error}",
            output.display()
        )
    })?;

    Ok(version)
}
