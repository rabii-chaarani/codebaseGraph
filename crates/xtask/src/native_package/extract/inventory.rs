mod entry;
use crate::native_package::{expected_package_files, NativeTarget};
use entry::record;
use flate2::read::GzDecoder;
use std::{collections::BTreeSet, fs::File, path::Path};
pub(super) fn check(archive_path: &Path, target: NativeTarget) -> Result<(), String> {
    let file = File::open(archive_path)
        .map_err(|error| format!("failed to open {}: {error}", archive_path.display()))?;
    let mut archive = tar::Archive::new(GzDecoder::new(file));
    let expected = expected_package_files(target);
    let mut actual = BTreeSet::new();
    for entry in archive.entries().map_err(|error| error.to_string())? {
        let entry = entry.map_err(|error| error.to_string())?;
        record(&entry, &expected, &mut actual)?;
    }
    if actual != expected {
        return Err(format!(
            "native archive entries do not match contract: expected {expected:?}, got {actual:?}"
        ));
    }
    Ok(())
}
