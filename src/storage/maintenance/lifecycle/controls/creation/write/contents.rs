use super::super::super::invalid_control_io;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};

pub(super) fn verify(file: &mut File, bytes: &[u8], readback: &mut [u8]) -> std::io::Result<()> {
    if file.metadata()?.len() != bytes.len() as u64 {
        return Err(invalid_control_io());
    }
    file.seek(SeekFrom::Start(0))?;
    file.read_exact(&mut readback[..bytes.len()])?;
    if &readback[..bytes.len()] != bytes {
        return Err(invalid_control_io());
    }
    Ok(())
}
