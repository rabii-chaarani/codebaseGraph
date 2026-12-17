use crate::{
    macos, native_package::write_internal_checksums, native_target::NativeTarget,
    support::copy_file,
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
    let library = broken.join(macos::PAYLOAD_FILES[0]);
    if failure == "missing" {
        fs::remove_file(&library).map_err(|error| error.to_string())?;
    } else {
        fs::write(&library, b"not a compatible Mach-O library\n")
            .map_err(|error| error.to_string())?;
        if failure == "incompatible" {
            write_internal_checksums(&broken, target)?;
        }
    }
    Ok(broken)
}
