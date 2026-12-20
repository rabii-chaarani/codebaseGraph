use sha2::{Digest, Sha256};

use crate::storage::locks::{FixedControlError, FixedControlKind, FixedFileStamp};

use super::super::super::errors::fixed_invalid;

pub(super) fn file_digest(
    file: &std::fs::File,
) -> Result<([u8; 32], FixedFileStamp), FixedControlError> {
    let stamp = FixedFileStamp::capture(file, FixedControlKind::File)?;
    if stamp.len() > 8 * 1024 * 1024 {
        return Err(fixed_invalid());
    }
    let mut hash = Sha256::new();
    crate::storage::maintenance::file_reads::hash(file, stamp.len(), &mut hash)?;
    stamp.recheck(file)?;
    Ok((hash.finalize().into(), stamp))
}
