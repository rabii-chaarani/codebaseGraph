use crate::storage::maintenance::legacy::association::{
    fixed, hex, BackupCache, FixedControlKind, FixedFileStamp, LegacyIssue, RootedDirectory,
};

pub(super) fn capture(
    root: &RootedDirectory,
    key: [u8; 32],
    name: &[u8],
) -> Result<BackupCache, LegacyIssue> {
    let hex = hex(key);
    let prefix = root.open_directory_readonly(&hex[..2])?;
    match prefix.open_directory_readonly(&hex) {
        Ok(_) => return Err(LegacyIssue::Unknown),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(e.into()),
    }
    let directory = prefix.open_directory_readonly(name)?;
    let file = directory.open_readonly_file(b"partition.json")?;
    let mut owned = [0; 128];
    owned[..name.len()].copy_from_slice(name);
    Ok(BackupCache {
        key,
        name: owned,
        len: name.len() as u8,
        directory: directory.identity(),
        stamp: FixedFileStamp::capture(&file, FixedControlKind::File).map_err(fixed)?,
    })
}
