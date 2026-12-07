use crate::storage::maintenance::collection::backup::{changed, File, FixedControlError};

use crate::storage::locks::read_fixed_range;
use sha2::{Digest, Sha256};

pub(super) fn digest(
    file: &File,
    len: u64,
    cancel: &dyn Fn() -> bool,
) -> Result<[u8; 32], FixedControlError> {
    let mut bytes = [0; 4096];
    let mut offset = 0;
    let mut digest = Sha256::new();
    while offset < len {
        if cancel() {
            return Err(changed());
        }
        let n = usize::try_from((len - offset).min(bytes.len() as u64)).map_err(|_| changed())?;
        read_fixed_range(file, offset, &mut bytes[..n])?;
        digest.update(&bytes[..n]);
        offset += n as u64;
    }
    Ok(digest.finalize().into())
}
