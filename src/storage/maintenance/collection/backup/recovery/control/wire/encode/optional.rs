use crate::storage::maintenance::collection::backup::{FixedFileStamp, RetainedAssociationPrefix};

use super::Bytes;

pub(super) fn set(
    out: &mut Bytes,
    receipt: Option<FixedFileStamp>,
    prefix: Option<RetainedAssociationPrefix>,
) {
    if let Some(receipt) = receipt {
        out[1832] = 1;
        receipt.encode_checkpoint((&mut out[1840..1920]).try_into().unwrap());
    }
    if let Some(prefix) = prefix {
        out[1920..1928].copy_from_slice(&prefix.len.to_le_bytes());
        out[1928..1960].copy_from_slice(&prefix.digest);
    }
}
