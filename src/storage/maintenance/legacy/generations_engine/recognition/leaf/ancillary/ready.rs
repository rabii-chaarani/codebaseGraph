use super::{invalid, File, FixedControlError, FixedFileStamp};
use std::io::{Read, Seek, SeekFrom};

pub(super) fn verify(file: &mut File, stamp: FixedFileStamp) -> Result<(), FixedControlError> {
    let mut bytes = [0; 64];
    if stamp.len() == 0 || stamp.len() > bytes.len() as u64 {
        return Err(invalid());
    }
    file.seek(SeekFrom::Start(0))?;
    let marker = &mut bytes[..stamp.len() as usize];
    file.read_exact(marker)?;
    if marker != b"prepared\n"
        && (!marker.ends_with(b"\n") || !marker[..marker.len() - 1].iter().all(u8::is_ascii_digit))
    {
        return Err(invalid());
    }
    Ok(())
}
