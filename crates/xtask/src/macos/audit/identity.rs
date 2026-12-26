use super::MachOKind;
use crate::macos::{load_commands::read_dylib_id, PAYLOAD_FILES};
use std::path::Path;

pub(super) fn identity(path: &Path, kind: MachOKind) -> Result<(), String> {
    if matches!(kind, MachOKind::Ssl | MachOKind::Crypto) {
        let id = read_dylib_id(path)?;
        let expected_id = if matches!(kind, MachOKind::Ssl) {
            format!("@loader_path/{}", PAYLOAD_FILES[0])
        } else {
            format!("@loader_path/{}", PAYLOAD_FILES[1])
        };
        if id != expected_id {
            return Err(format!(
                "{} has unexpected dylib ID: expected {expected_id}, got {id}",
                path.display()
            ));
        }
    }
    Ok(())
}
