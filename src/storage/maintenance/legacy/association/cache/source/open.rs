use crate::storage::maintenance::legacy::association::{
    fixed, hex, BackupCache, LegacyIssue, RootedDirectory,
};
use std::fs::File;

mod selected;

pub(in crate::storage::maintenance::legacy::association) fn open_cache(
    root: &RootedDirectory,
    key: [u8; 32],
    backup: Option<BackupCache>,
) -> Result<File, LegacyIssue> {
    let name = hex(key);
    let prefix = root.open_directory_readonly(&name[..2])?;
    let directory = if let Some(b) = backup.filter(|b| b.key == key) {
        selected::open(&prefix, &name, b)?
    } else {
        prefix.open_directory_readonly(&name)?
    };
    let file = directory.open_readonly_file(b"partition.json")?;
    if let Some(b) = backup.filter(|b| b.key == key) {
        b.stamp.recheck(&file).map_err(fixed)?;
    }
    Ok(file)
}
