mod current;
mod frames;

use super::super::{files::exact::read_exact, history::ReceiptBinding, OriginScope, MAX_BYTES};
use crate::error::NativeError;
use std::fs::File;
use {crate::storage::locks::FileIdentity, crate::storage::locks::FixedFileStamp};

pub(super) struct RestorationProof {
    receipt: FixedFileStamp,
    nonce: [u8; 32],
}

pub(super) fn read(
    receipt: &File,
    before: FixedFileStamp,
    scope: OriginScope,
    directory: FileIdentity,
    key: [u8; 32],
) -> Result<Option<RestorationProof>, NativeError> {
    if before.len() != MAX_BYTES as u64 {
        return Ok(None);
    }
    let bytes = read_exact::<MAX_BYTES>(receipt)?;
    let binding = ReceiptBinding::new(scope, key, directory, before.identity());
    Ok(
        frames::observe(&bytes, &binding, receipt)?.map(|nonce| RestorationProof {
            receipt: before,
            nonce,
        }),
    )
}
