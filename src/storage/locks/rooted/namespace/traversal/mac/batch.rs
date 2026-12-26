mod kind;
mod record;

use crate::storage::locks::rooted::namespace::traversal::child_name;
use std::io;

pub(super) fn visit(
    mut bytes: &[u8],
    count: libc::c_int,
    directories_only: bool,
    visit: &mut impl FnMut(&[u8]) -> io::Result<()>,
) -> io::Result<()> {
    for _ in 0..count {
        let (record, remaining) = record::next_record(bytes)?;
        let name = record::read_name(record)?;
        if !kind::known_non_directory(record, directories_only)? && child_name(name) {
            visit(name)?;
        }
        bytes = remaining;
    }
    Ok(())
}
