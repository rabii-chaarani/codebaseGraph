mod digest;
use super::NativeTarget;
use crate::support::sha256_file;
pub(super) use digest::parse;
use std::{collections::BTreeSet, fs, path::Path};

pub(crate) fn write_internal_checksums(
    directory: &Path,
    target: NativeTarget,
) -> Result<(), String> {
    let mut text = String::new();
    for name in target.payload_files() {
        text.push_str(&format!(
            "{}  {name}\n",
            sha256_file(&directory.join(name))?
        ));
    }
    fs::write(directory.join("checksums.txt"), text).map_err(|error| error.to_string())
}

pub(crate) fn validate_internal_checksums(
    directory: &Path,
    target: NativeTarget,
) -> Result<(), String> {
    let text = fs::read_to_string(directory.join("checksums.txt"))
        .map_err(|error| format!("failed to read checksums.txt: {error}"))?;
    let checksums = parse(&text)?;
    let expected_names: BTreeSet<String> = target
        .payload_files()
        .into_iter()
        .map(str::to_string)
        .collect();
    if checksums.keys().cloned().collect::<BTreeSet<_>>() != expected_names {
        return Err("checksums.txt does not contain the exact packaged payload".to_string());
    }
    for (name, expected) in checksums {
        let actual = sha256_file(&directory.join(&name))?;
        if actual != expected {
            return Err(format!("SHA256 mismatch for {name}"));
        }
    }
    Ok(())
}
