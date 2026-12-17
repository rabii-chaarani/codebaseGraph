use crate::native_target::NativeTarget;
use crate::native_target::NATIVE_TARGETS;
use std::collections::BTreeSet;
use std::path::PathBuf;

pub(super) fn find(files: &[PathBuf]) -> Result<Vec<PathBuf>, String> {
    let provenance_files: Vec<PathBuf> = files
        .iter()
        .filter(|path| {
            path.file_name()
                .is_some_and(|name| name == "provenance.json")
        })
        .cloned()
        .collect();
    if provenance_files.len() != NATIVE_TARGETS.len() {
        return Err(format!(
            "expected {} provenance files, found {}",
            NATIVE_TARGETS.len(),
            provenance_files.len()
        ));
    }
    Ok(provenance_files)
}
pub(super) fn verify(
    validated_targets: BTreeSet<NativeTarget>,
    files: Vec<PathBuf>,
    expected_files: BTreeSet<PathBuf>,
) -> Result<(), String> {
    let all_targets: BTreeSet<NativeTarget> = NATIVE_TARGETS.into_iter().collect();
    if validated_targets != all_targets {
        return Err(format!(
            "native artifact targets are incomplete: expected {all_targets:?}, got {validated_targets:?}"
        ));
    }
    let actual_files: BTreeSet<PathBuf> = files.into_iter().collect();
    if actual_files != expected_files {
        return Err("artifact input contains unexpected or missing files".to_string());
    }
    println!("validated {} native artifact targets", NATIVE_TARGETS.len());
    Ok(())
}
