use super::MachOKind;
use crate::macos::{is_apple_system_library, load_commands::read_dependencies, PAYLOAD_FILES};
use std::{collections::BTreeSet, path::Path};

pub(super) fn audit(path: &Path, kind: MachOKind) -> Result<(), String> {
    let dependencies = read_dependencies(path, matches!(kind, MachOKind::Ssl | MachOKind::Crypto))?;
    let expected = match kind {
        MachOKind::Executable => vec![
            format!("@executable_path/{}", PAYLOAD_FILES[0]),
            format!("@executable_path/{}", PAYLOAD_FILES[1]),
        ],
        MachOKind::Ssl => vec![format!("@loader_path/{}", PAYLOAD_FILES[1])],
        MachOKind::Crypto => Vec::new(),
    };
    let actual: Vec<String> = dependencies
        .into_iter()
        .filter(|dependency| !is_apple_system_library(dependency))
        .collect();
    let actual_set: BTreeSet<&str> = actual.iter().map(String::as_str).collect();
    let expected_set: BTreeSet<&str> = expected.iter().map(String::as_str).collect();
    if actual.len() != actual_set.len() || actual_set != expected_set {
        return Err(format!(
            "{} has unexpected non-system dependencies: expected {expected:?}, got {actual:?}",
            path.display()
        ));
    }
    super::identity::identity(path, kind)
}
