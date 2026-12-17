mod executables;
pub(super) use executables::executable_paths;
mod payload;
use super::{
    audit::{audit_macho, MachOKind},
    verify_signature, PAYLOAD_FILES,
};
use std::{env, path::Path};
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
    let ssl = package.join(PAYLOAD_FILES[0]);
    let crypto = package.join(PAYLOAD_FILES[1]);
    payload::check(package)?;
    for path in [&crypto, &ssl, &graph, &wiki] {
        verify_signature(path)?;
    }
    audit_macho(&crypto, MachOKind::Crypto)?;
    audit_macho(&ssl, MachOKind::Ssl)?;
    audit_macho(&graph, MachOKind::Executable)?;
    audit_macho(&wiki, MachOKind::Executable)?;
    Ok(())
}
