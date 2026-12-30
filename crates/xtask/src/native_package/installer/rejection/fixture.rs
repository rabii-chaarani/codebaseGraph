use crate::{
    native_package::write_internal_checksums, native_target::NativeTarget, support::copy_file,
};
use std::{
    fs,
    path::{Path, PathBuf},
};

pub(super) fn build(
    target: NativeTarget,
    source: &Path,
    staging: &Path,
    failure: &str,
) -> Result<PathBuf, String> {
    let broken = staging.join(format!("{failure} runtime"));
    fs::create_dir(&broken).map_err(|error| error.to_string())?;
    for (name, _) in target.package_files() {
        copy_file(source.join(name), broken.join(name))?;
    }
    let executable = broken.join(target.binary_names().0);
    if failure == "missing" {
        fs::remove_file(&executable).map_err(|error| error.to_string())?;
    } else {
        fs::write(&executable, b"not a compatible Mach-O executable\n")
            .map_err(|error| error.to_string())?;
        if failure == "incompatible" {
            write_internal_checksums(&broken, target)?;
        }
    }
    Ok(broken)
}
