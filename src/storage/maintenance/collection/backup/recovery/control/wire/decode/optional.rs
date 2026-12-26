use super::{Bytes, FixedControlError, FixedFileStamp, RetainedAssociationPrefix};

pub(super) fn receipt(wire: &Bytes) -> Result<Option<FixedFileStamp>, FixedControlError> {
    if wire[1832] == 1 {
        return FixedFileStamp::decode_checkpoint(wire[1840..1920].try_into().unwrap()).map(Some);
    }
    Ok(None)
}

pub(super) fn prefix(wire: &Bytes) -> Option<RetainedAssociationPrefix> {
    let len = u64::from_le_bytes(wire[1920..1928].try_into().unwrap());
    (len != 0).then(|| RetainedAssociationPrefix {
        len,
        digest: wire[1928..1960].try_into().unwrap(),
    })
}
