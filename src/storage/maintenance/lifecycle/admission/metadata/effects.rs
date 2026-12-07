mod control;
mod range;
mod spend;
mod stream;

use super::super::{FixedLockedFile, RootOriginBinding};
use crate::storage::maintenance::lifecycle::controls::CommitFact;
use std::fs::File;

#[cfg(test)]
pub(crate) use range::METADATA_WRITE_CUT;

/// Only the prebound metadata stream/slots are reachable through this facade.
/// No payload directory/path/handle or destination writer authority is exposed.
pub(crate) struct PrivateMetadataMutation<'a> {
    pub(in crate::storage::maintenance::lifecycle::admission::metadata) origin: RootOriginBinding,
    pub(in crate::storage::maintenance::lifecycle::admission::metadata) selector:
        &'a FixedLockedFile,
    pub(in crate::storage::maintenance::lifecycle::admission::metadata) data: [&'a File; 2],
    pub(in crate::storage::maintenance::lifecycle::admission::metadata) stream: &'a File,
    pub(in crate::storage::maintenance::lifecycle::admission::metadata) stream_len: u64,
    pub(in crate::storage::maintenance::lifecycle::admission::metadata) read: &'a mut [u8],
    pub(in crate::storage::maintenance::lifecycle::admission::metadata) committed:
        Option<CommitFact>,
    pub(in crate::storage::maintenance::lifecycle::admission::metadata) remaining_effects: usize,
    pub(in crate::storage::maintenance::lifecycle::admission::metadata) usable: bool,
    pub(in crate::storage::maintenance::lifecycle::admission::metadata) recovery_pending: bool,
}
