mod executables;
use super::{audit::audit_macho, signing, verify_signature};
pub(super) use executables::executable_paths;
use std::{env, path::Path};

pub fn sign_package(package: &Path) -> Result<(), String> {
    let (graph, wiki) = executable_paths(package)?;
    signing::finish(&graph, &wiki)?;
    validate_package(package)
}

/// Audit a final package on the matching native macOS ARM64 build host.
pub fn validate_package(package: &Path) -> Result<(), String> {
    if (env::consts::OS, env::consts::ARCH) != ("macos", "aarch64") {
        return Err(format!(
            "macOS package audit requires a native macOS/aarch64 host, current host is {}/{}",
            env::consts::OS,
            env::consts::ARCH
        ));
    }
    let (graph, wiki) = executable_paths(package)?;
    for path in [&graph, &wiki] {
        verify_signature(path)?;
        audit_macho(path)?;
    }
    Ok(())
}
