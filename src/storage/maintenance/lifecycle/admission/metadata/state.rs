mod retained;

pub(super) use retained::RetainedPreparation;

use super::super::{Entry, FixedControlScratch, MemoryBox, ReservedBytes, RootOriginBinding};
use crate::storage::maintenance::lifecycle::controls::{CommitFact, RecoveryStep};
use std::fs::File;

pub(crate) struct PreparedPrivateMetadata {
    pub(in crate::storage::maintenance::lifecycle::admission) origin: RootOriginBinding,
    pub(in crate::storage::maintenance::lifecycle::admission) coordination_header:
        [u8; crate::storage::locks::COORDINATION_HEADER_BYTES],
    pub(in crate::storage::maintenance::lifecycle::admission) root: Entry,
    pub(in crate::storage::maintenance::lifecycle::admission) root_use: Entry,
    pub(in crate::storage::maintenance::lifecycle::admission) cohort: Entry,
    pub(in crate::storage::maintenance::lifecycle::admission) binding: Entry,
    pub(in crate::storage::maintenance::lifecycle::admission) selector: Entry,
    pub(in crate::storage::maintenance::lifecycle::admission) data: [Entry; 2],
    pub(in crate::storage::maintenance::lifecycle::admission) data_files: [File; 2],
    pub(in crate::storage::maintenance::lifecycle::admission) stream: Entry,
    pub(in crate::storage::maintenance::lifecycle::admission) stream_file: File,
    pub(in crate::storage::maintenance::lifecycle::admission) images: ReservedBytes,
    pub(in crate::storage::maintenance::lifecycle::admission) read: ReservedBytes,
    pub(in crate::storage::maintenance::lifecycle::admission) scratch:
        MemoryBox<FixedControlScratch>,
    pub(in crate::storage::maintenance::lifecycle::admission) committed: Option<CommitFact>,
    pub(in crate::storage::maintenance::lifecycle::admission) recovery: RecoveryStep,
    pub(in crate::storage::maintenance::lifecycle::admission) _retained: RetainedPreparation,
}
