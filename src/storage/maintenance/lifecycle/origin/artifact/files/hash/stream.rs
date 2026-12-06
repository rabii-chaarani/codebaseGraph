use crate::error::NativeError;
use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};

pub(super) fn digest(
    mut cursor: &File,
    cancel: &dyn Fn() -> bool,
) -> Result<(u64, [u8; 32]), NativeError> {
    cursor.seek(SeekFrom::Start(0))?;
    let mut bytes = [0; 8192];
    let mut hash = Sha256::new();
    let mut len = 0u64;
    loop {
        if cancel() {
            return Err(std::io::Error::from(std::io::ErrorKind::Interrupted).into());
        }
        let n = cursor.read(&mut bytes)?;
        if n == 0 {
            break;
        }
        len = len
            .checked_add(n as u64)
            .ok_or_else(|| NativeError::InvalidInput("artifact_origin_length_overflow".into()))?;
        hash.update(&bytes[..n]);
    }
    Ok((len, hash.finalize().into()))
}
