use super::ControlFailure;
use sha2::{Digest, Sha256};

mod presence;

pub(super) fn validate(bytes: &[u8]) -> Result<(), ControlFailure> {
    if bytes.len() != 512
        || &bytes[..8] != b"CGWSCP01"
        || !matches!(bytes[8], 1..=3)
        || bytes[9] > 1
        || bytes[10] > 1
        || bytes[11..16]
            .iter()
            .chain(&bytes[384..480])
            .any(|byte| *byte != 0)
    {
        return Err(ControlFailure::Version);
    }
    if !presence::valid(bytes) || Sha256::digest(&bytes[..480]).as_slice() != &bytes[480..] {
        return Err(ControlFailure::Version);
    }
    Ok(())
}
