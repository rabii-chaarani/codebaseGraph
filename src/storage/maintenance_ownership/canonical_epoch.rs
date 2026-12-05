use std::path::Path;

use crate::storage::locks::{FixedFileStamp, COORDINATION_HEADER_BYTES};

use super::ReferenceEpoch;

mod advance;
mod guard;
pub(super) mod io;
pub(super) mod prepare;

pub(in crate::storage) use advance::with_canonical_epoch_handles;
pub(in crate::storage) use guard::EpochLock;

// A prepared frame borrows paths and both encoded epochs from the caller's
// reserved work. It can establish only the exact epoch transition.
pub(in crate::storage) struct CanonicalEpochPaths<'a> {
    pub(in crate::storage) root: &'a Path,
    pub(in crate::storage) destination: &'a Path,
    pub(in crate::storage) writer: &'a Path,
    pub(in crate::storage) root_use: &'a Path,
    pub(in crate::storage) cohort: &'a Path,
    pub(in crate::storage) epoch: &'a Path,
    pub(in crate::storage) activity: &'a Path,
    pub(in crate::storage) serial: &'a Path,
    pub(in crate::storage) reference_roots: [Option<&'a Path>; 2],
}
pub(in crate::storage) struct CanonicalEpochFrame<'a> {
    pub(in crate::storage) paths: CanonicalEpochPaths<'a>,
    pub(in crate::storage) expected: &'a ReferenceEpoch,
    pub(in crate::storage) bytes: &'a [u8],
    pub(in crate::storage) cohort: FixedFileStamp,
    pub(in crate::storage) coordination_header: [u8; COORDINATION_HEADER_BYTES],
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct CanonicalEpochAdvance {
    pub(crate) before: u64,
    pub(crate) after: u64,
}
