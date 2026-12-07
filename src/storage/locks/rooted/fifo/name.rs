use crate::storage::locks::rooted::name::checked_relative_name;

pub(super) const WRITERS_FIFO: &[u8] = b"writers.fifo";

pub(super) fn checked_fifo_name(name: &[u8]) -> std::io::Result<[u8; 256]> {
    if name != WRITERS_FIFO
        && !(name.len() == 69
            && &name[..5] == b"fifo-"
            && name[5..]
                .iter()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(b)))
    {
        return Err(std::io::ErrorKind::InvalidInput.into());
    }
    checked_relative_name(name)
}
