mod batch;
mod read;

use super::{io, RootedDirectory};

pub(super) fn visit_entries(
    root: &RootedDirectory,
    bytes: &mut [u8; 4096],
    directories_only: bool,
    visit: &mut impl FnMut(&[u8]) -> io::Result<()>,
) -> io::Result<()> {
    let directory = read::reopen(root)?;
    let mut attributes = read::attributes(directories_only);
    loop {
        let count = read::read_batch(&directory, &mut attributes, bytes)?;
        if count == 0 {
            return Ok(());
        }
        batch::visit(bytes, count, directories_only, visit)?;
    }
}
