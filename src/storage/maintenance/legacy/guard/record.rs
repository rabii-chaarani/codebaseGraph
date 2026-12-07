pub(super) mod image;
pub(super) mod read;
mod write;

use super::phase::LegacyPhase;
use crate::storage::maintenance::lifecycle::admission::LegacyConfirmationSource;
use {crate::storage::locks::FileIdentity, crate::storage::locks::FixedFileStamp};

/// Facts inside one slot. Custody is verified separately against the source
/// binding and the current state of the owned gate and publisher files.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::storage) struct Record {
    pub(in crate::storage) phase: LegacyPhase,
    pub(in crate::storage) version: u64,
    pub(in crate::storage) member: FileIdentity,
    pub(in crate::storage) database: Option<FixedFileStamp>,
    pub(in crate::storage) manifest: Option<FixedFileStamp>,
    pub(in crate::storage) cache: FileIdentity,
    pub(in crate::storage) root_use: FileIdentity,
    pub(in crate::storage) confirmation: [u8; 32],
    pub(in crate::storage) job: [u8; 32],
    pub(in crate::storage) member_name: [u8; 128],
    pub(in crate::storage) member_len: usize,
    pub(in crate::storage) freeze_cache: bool,
    pub(in crate::storage) operator_generation: u64,
    pub(in crate::storage) operator_pending: bool,
    pub(in crate::storage) pending_source_stamp: Option<FixedFileStamp>,
    pub(in crate::storage) root_default_source: Option<LegacyConfirmationSource>,
}

impl Record {
    pub(super) fn permits_primary_use(&self) -> bool {
        self.phase == LegacyPhase::Active && !self.operator_pending
    }
}
