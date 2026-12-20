mod batch;
mod read;

use std::fs::File;

pub(super) fn visit_entries(
    directory: &File,
    bytes: &mut super::EntryBuffer,
    directories_only: bool,
    visit: &mut impl FnMut(&[u8]) -> super::VisitResult,
) -> super::VisitResult {
    read::rewind(directory)?;
    loop {
        let filled = read::read_batch(directory, bytes)?;
        if filled.is_empty() {
            return Ok(());
        }
        batch::visit(filled, directories_only, visit)?;
    }
}
