use std::io;

pub(super) fn next_record(bytes: &[u8]) -> io::Result<(&[u8], &[u8])> {
    if bytes.len() < 20 {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let length = u16::from_ne_bytes(bytes[16..18].try_into().unwrap()) as usize;
    if length < 20 || length > bytes.len() {
        return Err(io::ErrorKind::InvalidData.into());
    }
    Ok(bytes.split_at(length))
}

pub(super) fn read_name(record: &[u8]) -> io::Result<&[u8]> {
    let field = &record[19..];
    let end = field
        .iter()
        .position(|byte| *byte == 0)
        .ok_or(io::ErrorKind::InvalidData)?;
    Ok(&field[..end])
}
