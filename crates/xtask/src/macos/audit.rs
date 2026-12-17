mod dependencies;
mod identity;
mod platform;
use std::path::Path;

#[derive(Clone, Copy)]
pub(super) enum MachOKind {
    Executable,
    Ssl,
    Crypto,
}

pub(super) fn audit_macho(path: &Path, kind: MachOKind) -> Result<(), String> {
    platform::architecture(path)?;
    platform::commands(path)?;
    dependencies::audit(path, kind)
}
