use super::*;
pub(super) fn equal_contents(
    existing: impl Read + std::io::Seek,
    candidate: impl Read + std::io::Seek,
) -> Result<bool, NativeError> {
    use std::io::SeekFrom;
    let (mut left, mut right) = (existing, candidate);
    left.seek(SeekFrom::Start(0))?;
    right.seek(SeekFrom::Start(0))?;
    let mut a = [0; 8192];
    let mut b = [0; 8192];
    loop {
        let na = left.read(&mut a)?;
        let nb = right.read(&mut b)?;
        if na != nb || a[..na] != b[..nb] {
            return Ok(false);
        }
        if na == 0 {
            break;
        }
    }
    Ok(true)
}
