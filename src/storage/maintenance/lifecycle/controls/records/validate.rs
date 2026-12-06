use super::super::ControlFailure;
use sha2::{Digest, Sha256};

pub(super) fn validate<'a>(
    bytes: &'a [u8],
    len: usize,
    magic: &[u8; 8],
    incarnation: &[u8; 32],
) -> Result<&'a [u8], ControlFailure> {
    if bytes.len() != len {
        return Err(ControlFailure::Size);
    }
    if &bytes[..8] != magic {
        return Err(ControlFailure::Version);
    }
    if &bytes[8..40] != incarnation {
        return Err(ControlFailure::Incarnation);
    }
    let end = len - 32;
    if Sha256::digest(&bytes[..end]).as_slice() != &bytes[end..] {
        return Err(ControlFailure::Checksum);
    }
    Ok(bytes)
}
