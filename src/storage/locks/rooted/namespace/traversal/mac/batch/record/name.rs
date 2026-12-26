use std::io;

pub(in crate::storage::locks::rooted::namespace::traversal::mac::batch) fn read_name(
    record: &[u8],
) -> io::Result<&[u8]> {
    let relative = i32::from_ne_bytes(record[24..28].try_into().unwrap());
    let name_len = u32::from_ne_bytes(record[28..32].try_into().unwrap()) as usize;
    let start = 24usize
        .checked_add_signed(relative as isize)
        .ok_or(io::ErrorKind::InvalidData)?;
    let end = start
        .checked_add(name_len)
        .ok_or(io::ErrorKind::InvalidData)?;
    if name_len == 0 || end > record.len() || record[end - 1] != 0 {
        return Err(io::ErrorKind::InvalidData.into());
    }
    Ok(&record[start..end - 1])
}
