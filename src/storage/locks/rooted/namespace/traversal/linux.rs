mod batch;
mod read;

use std::{fs::File, io};

pub(super) fn visit_entries(
    directory: &File,
    bytes: &mut [u8; 4096],
    directories_only: bool,
    visit: &mut impl FnMut(&[u8]) -> io::Result<()>,
) -> io::Result<()> {
    read::rewind(directory)?;
    loop {
        let filled = read::read_batch(directory, bytes)?;
        if filled.is_empty() {
            return Ok(());
        }
        batch::visit(filled, directories_only, visit)?;
    }
}
