mod archive;
mod checksums;
mod extract;
mod installer;
#[cfg(test)]
mod tests;

use crate::native_target::NativeTarget;
pub(crate) use archive::create_native_archive;
pub(crate) use checksums::{validate_internal_checksums, write_internal_checksums};
pub(crate) use extract::extract_and_validate_native_archive;
pub(crate) use installer::{
    dry_run_installer, install_macos_package, verify_macos_install_rejects_bad_runtime,
};
#[cfg(unix)]
use std::fs;
use std::{collections::BTreeSet, path::Path};

#[cfg(unix)]
pub(crate) fn set_executable(path: &Path) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    let mut permissions = fs::metadata(path)
        .map_err(|error| error.to_string())?
        .permissions();
    permissions.set_mode(0o755);
    fs::set_permissions(path, permissions).map_err(|error| error.to_string())
}

#[cfg(not(unix))]
pub(crate) fn set_executable(_path: &Path) -> Result<(), String> {
    Ok(())
}

pub(crate) fn expected_package_files(target: NativeTarget) -> BTreeSet<String> {
    target
        .package_files()
        .into_iter()
        .map(|(name, _)| name.to_string())
        .collect()
}
