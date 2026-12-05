use super::{
    evidence::{descriptor_bytes, verify_descriptor},
    prelease::prelease_directory_is_empty,
    real_directory,
};
use crate::storage::locks;
use std::{fs, path::Path};

/// Nonmutating proof check for maintenance holding the exact lifecycle lease.
/// Reuse the guardian's v2 receipt/FIFO/job policy; never authorize persisted PIDs.
pub(crate) fn lifecycle_empty_with_owned(
    path: &Path,
    lease: &locks::LockedFile,
) -> Result<bool, String> {
    if !lease
        .verifies(&path.join("lease"), locks::LockMode::Exclusive)
        .map_err(|e| e.to_string())?
        || !real_directory(path)
    {
        return Ok(false);
    }
    for name in ["ready.json", "proof.json", "receipt.json"] {
        match fs::symlink_metadata(path.join(name)) {
            Ok(metadata) => {
                if metadata.file_type().is_symlink() || !metadata.is_file() {
                    return Ok(false);
                }
                let file = fs::File::open(path.join(name)).map_err(|error| error.to_string())?;
                if locks::file_link_count(&file).map_err(|error| error.to_string())? != 1 {
                    return Ok(false);
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
            Err(e) => return Err(e.to_string()),
        }
    }
    let Some(bytes) = descriptor_bytes(path).map_err(|error| error.to_string())? else {
        return Ok(prelease_directory_is_empty(path, true));
    };
    verify_descriptor(path, &bytes)
}
