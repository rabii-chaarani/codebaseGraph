mod name;

pub(super) use self::name::read_name;
use std::io;

pub(super) fn next_record(bytes: &[u8]) -> io::Result<(&[u8], &[u8])> {
    if bytes.len() < 32 {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let length = u32::from_ne_bytes(bytes[..4].try_into().unwrap()) as usize;
    if length < 32 || length > bytes.len() {
        return Err(io::ErrorKind::InvalidData.into());
    }
    Ok(bytes.split_at(length))
}
