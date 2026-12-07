mod record;

use crate::storage::locks::rooted::namespace::traversal::child_name;
use std::io;

pub(super) fn visit(
    mut bytes: &[u8],
    directories_only: bool,
    visit: &mut impl FnMut(&[u8]) -> io::Result<()>,
) -> io::Result<()> {
    while !bytes.is_empty() {
        let (record, remainder) = record::next_record(bytes)?;
        let name = record::read_name(record)?;
        let kind = record[18];
        if child_name(name)
            && (!directories_only || kind == libc::DT_UNKNOWN || kind == libc::DT_DIR)
        {
            visit(name)?;
        }
        bytes = remainder;
    }
    Ok(())
}
