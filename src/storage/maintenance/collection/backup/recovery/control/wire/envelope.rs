use crate::storage::maintenance::collection::backup::{changed, FixedControlError};

use super::{Bytes, DIGEST_OFFSET, MAGIC};
use sha2::{Digest, Sha256};

mod reserved;

pub(super) fn require(wire: &Bytes) -> Result<(), FixedControlError> {
    if &wire[..8] != MAGIC {
        return Err(changed());
    }
    reserved::require(wire)?;
    if Sha256::digest(&wire[..DIGEST_OFFSET])[..] != wire[DIGEST_OFFSET..] {
        return Err(changed());
    }
    Ok(())
}

pub(super) fn seal(wire: &mut Bytes) {
    let digest = Sha256::digest(&wire[..DIGEST_OFFSET]);
    wire[DIGEST_OFFSET..].copy_from_slice(&digest);
}
