use super::{entry, pax::validate_pax_global_metadata};
use flate2::read::GzDecoder;
use std::{collections::BTreeSet, fs::File, path::Path};

pub(super) fn validate(archive_path: &Path) -> Result<(), String> {
    let file = File::open(archive_path)
        .map_err(|error| format!("failed to open verified OpenSSL archive: {error}"))?;
    let mut archive = tar::Archive::new(GzDecoder::new(file));
    let mut seen = BTreeSet::new();
    let mut root_directory = false;
    let mut license_file = false;
    for entry in archive
        .entries()
        .map_err(|error| format!("failed to read OpenSSL source archive: {error}"))?
    {
        let mut entry =
            entry.map_err(|error| format!("invalid OpenSSL source archive entry: {error}"))?;
        if entry.header().entry_type().is_pax_global_extensions() {
            validate_pax_global_metadata(&mut entry)?;
            continue;
        }
        let (is_root, is_license) = entry::inspect(&entry, &mut seen)?;
        root_directory |= is_root;
        license_file |= is_license;
    }
    if !root_directory || !license_file {
        return Err(
            "verified OpenSSL archive is missing its source directory or LICENSE.txt".into(),
        );
    }
    Ok(())
}
