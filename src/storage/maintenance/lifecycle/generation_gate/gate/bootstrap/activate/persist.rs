use std::fs::File;
use std::io::Write;

use crate::error::NativeError;
use crate::storage::locks::RootedDirectory;

pub(super) fn write(
    root: &RootedDirectory,
    mut binding_file: File,
    image: &[u8; 512],
) -> Result<(), NativeError> {
    // Persist every actual namespace/inode BEFORE publishing activation bytes.
    // Unsupported directory durability leaves an unactivated finite bootstrap;
    // ordinary native use may stay untracked, while root removal stays disabled.
    root.sync_namespace()?;
    binding_file.write_all(image)?;
    binding_file.sync_all()?;
    Ok(())
}
