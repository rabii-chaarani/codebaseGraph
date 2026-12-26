use super::super::invalid_control_io;
use crate::storage::locks::{FixedControlKind, FixedFileStamp};

pub(in crate::storage::maintenance::lifecycle::controls) fn read_exact_image<const N: usize>(
    file: &std::fs::File,
) -> std::io::Result<[u8; N]> {
    use std::io::{Read, Seek, SeekFrom};
    if file.metadata()?.len() != N as u64 {
        return Err(invalid_control_io());
    }
    let stamp =
        FixedFileStamp::capture(file, FixedControlKind::File).map_err(|_| invalid_control_io())?;
    let mut bytes = [0; N];
    let mut cursor = file;
    cursor.seek(SeekFrom::Start(0))?;
    cursor.read_exact(&mut bytes)?;
    stamp.recheck(file).map_err(|_| invalid_control_io())?;
    Ok(bytes)
}
