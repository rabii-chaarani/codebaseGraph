mod kernel;

use super::{io, RootedDirectory};

pub(super) fn rename(
    source: &RootedDirectory,
    source_name: &[u8; 256],
    destination: &RootedDirectory,
    target_name: &[u8; 256],
) -> io::Result<()> {
    let result = kernel::rename(source, source_name, destination, target_name)?;
    if result != 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(())
}
