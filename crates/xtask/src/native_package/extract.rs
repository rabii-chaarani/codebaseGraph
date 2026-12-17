mod inventory;
use super::{set_executable, validate_internal_checksums, NativeTarget};
use flate2::read::GzDecoder;
use std::{
    fs::{self, File},
    path::Path,
};

pub(crate) fn extract_and_validate_native_archive(
    archive_path: &Path,
    target: NativeTarget,
    destination: &Path,
) -> Result<(), String> {
    fs::create_dir_all(destination).map_err(|error| error.to_string())?;
    inventory::check(archive_path, target)?;
    let file = File::open(archive_path).map_err(|error| error.to_string())?;
    tar::Archive::new(GzDecoder::new(file))
        .unpack(destination)
        .map_err(|error| format!("failed to extract {}: {error}", archive_path.display()))?;
    for executable in [target.binary_names().0, target.binary_names().1] {
        set_executable(&destination.join(executable))?;
    }
    set_executable(&destination.join("install.sh"))?;
    validate_internal_checksums(destination, target)
}
