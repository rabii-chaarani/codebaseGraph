mod platform;
use crate::macos::load_commands::read_dependencies;
use std::path::{Component, Path};

pub(super) fn audit_macho(path: &Path) -> Result<(), String> {
    platform::architecture(path)?;
    platform::commands(path)?;
    validate_dependencies(path, &read_dependencies(path, false)?)
}

pub(super) fn validate_dependencies(path: &Path, dependencies: &[String]) -> Result<(), String> {
    for dependency in dependencies {
        let system =
            dependency.starts_with("/System/Library/") || dependency.starts_with("/usr/lib/");
        if !system
            || Path::new(dependency)
                .components()
                .any(|c| c == Component::ParentDir)
        {
            return Err(format!(
                "{} has unexpected dependency {dependency:?}",
                path.display()
            ));
        }
    }
    Ok(())
}
