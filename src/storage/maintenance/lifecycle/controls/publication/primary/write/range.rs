use crate::storage::maintenance::lifecycle::controls::invalid_control_io;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom, Write};

pub(super) fn write(
    file: &File,
    offset: u64,
    bytes: &[u8],
    readback: &mut [u8],
) -> std::io::Result<()> {
    let mut cursor = file;
    cursor.seek(SeekFrom::Start(offset))?;
    cursor.write_all(bytes)?;
    cursor.sync_all()?;
    cursor.seek(SeekFrom::Start(offset))?;
    cursor.read_exact(&mut readback[..bytes.len()])?;
    if &readback[..bytes.len()] != bytes {
        return Err(invalid_control_io());
    }
    Ok(())
}
