use super::pax;
use flate2::read::GzDecoder;
use std::{fs::File, path::Path};

pub(super) fn unpack(archive_path: &Path, root: &Path) -> Result<(), String> {
    let file = File::open(archive_path)
        .map_err(|error| format!("failed to reopen OpenSSL archive: {error}"))?;
    let mut archive = tar::Archive::new(GzDecoder::new(file));
    for entry in archive
        .entries()
        .map_err(|error| format!("failed to read verified OpenSSL source entries: {error}"))?
    {
        let mut entry =
            entry.map_err(|error| format!("invalid verified OpenSSL source entry: {error}"))?;
        if entry.header().entry_type().is_pax_global_extensions() {
            pax::validate_pax_global_metadata(&mut entry)?;
            continue;
        }
        if !entry
            .unpack_in(root)
            .map_err(|error| format!("failed to extract verified OpenSSL source entry: {error}"))?
        {
            return Err("verified OpenSSL source entry was rejected during extraction".into());
        }
    }
    Ok(())
}
