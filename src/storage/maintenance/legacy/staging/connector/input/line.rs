mod access;
mod read;

use super::super::super::StagingIssue;

pub(in crate::storage::maintenance::legacy::staging::connector) const LINE_BYTES: usize = 192;

pub(in crate::storage::maintenance::legacy::staging::connector) struct Line {
    pub(super) buffer: [u8; LINE_BYTES],
    pub(super) len: usize,
    pub(in crate::storage::maintenance::legacy::staging::connector) start: u64,
}
