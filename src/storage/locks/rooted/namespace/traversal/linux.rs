mod batch;
mod read;

use super::{io, RootedDirectory};

pub(super) fn visit_entries(
    root: &RootedDirectory,
    bytes: &mut [u8; 4096],
    directories_only: bool,
    visit: &mut impl FnMut(&[u8]) -> io::Result<()>,
) -> io::Result<()> {
    read::rewind(&root.directory)?;
    loop {
        let filled = read::read_batch(&root.directory, bytes)?;
        if filled.is_empty() {
            return Ok(());
        }
        batch::visit(filled, directories_only, visit)?;
    }
}
