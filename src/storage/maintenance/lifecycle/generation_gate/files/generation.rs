use crate::error::NativeError;
use crate::storage::locks::RootedDirectory;

use crate::storage::maintenance::lifecycle::generation_gate::names::directory::gen_name;

pub(crate) fn open_generation(
    root: &RootedDirectory,
    id: &[u8; 128],
    len: u8,
) -> Result<RootedDirectory, NativeError> {
    let (name, n) = gen_name(id, len)?;
    Ok(root
        .open_directory_readonly(b"generations")?
        .open_directory_readonly(&name[..n])?)
}
