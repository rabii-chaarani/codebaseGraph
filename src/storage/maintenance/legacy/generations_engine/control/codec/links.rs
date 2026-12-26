use crate::storage::locks::{FileIdentity, FixedControlError, FixedFileStamp};
use {
    crate::storage::maintenance::legacy::guard::id,
    crate::storage::maintenance::legacy::guard::read_id,
};

pub(super) fn write(bytes: &mut [u8], identity: Option<FileIdentity>) {
    if let Some(identity) = identity {
        id(bytes, identity);
    }
}

pub(super) fn read(bytes: &[u8; 16]) -> Option<FileIdentity> {
    (*bytes != [0; 16]).then(|| read_id(bytes))
}

pub(super) fn stamp(bytes: &[u8; 80]) -> Result<Option<FixedFileStamp>, FixedControlError> {
    if *bytes == [0; 80] {
        return Ok(None);
    }
    FixedFileStamp::decode_checkpoint(bytes).map(Some)
}
