use crate::ci::{git, MAX_BLOB_SIZE};
use std::path::Path;

pub(super) fn verify(
    root: &Path,
    current: &Path,
    relative: &str,
    blob: &str,
) -> Result<(), String> {
    let target = std::fs::read_link(current)
        .map_err(|_| format!("could not read flagged symlink target: {relative}"))?;
    let target_bytes = symlink_target_bytes(&target)
        .map_err(|_| format!("flagged symlink target is not representable: {relative}"))?;
    let expected = git(root, ["cat-file", "blob", blob], MAX_BLOB_SIZE as usize)
        .map_err(|_| format!("could not read expected symlink blob: {relative}"))?;
    if !expected.status.success() || expected.stdout != target_bytes {
        return Err(format!(
            "source checkout has tracked symlink changes: {relative}"
        ));
    }
    Ok(())
}

fn symlink_target_bytes(path: &Path) -> Result<Vec<u8>, ()> {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        Ok(path.as_os_str().as_bytes().to_vec())
    }
    #[cfg(windows)]
    {
        path.to_str()
            .map(|value| value.as_bytes().to_vec())
            .ok_or(())
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = path;
        Err(())
    }
}

pub(super) fn validate_mode(leaf: bool, mode: &str, relative: &str) -> Result<(), String> {
    if !leaf || mode != "120000" {
        return Err(format!(
            "flagged tracked path type differs from source mode: {relative}"
        ));
    }
    Ok(())
}
