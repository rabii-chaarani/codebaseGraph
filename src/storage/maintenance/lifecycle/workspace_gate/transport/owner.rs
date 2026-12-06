use crate::storage::locks::FixedFileStamp;
use {
    crate::storage::maintenance::lifecycle::controls::CommitFact,
    crate::storage::maintenance::lifecycle::controls::PublisherBinding,
};

use super::super::record::RemovalState;
use super::queue::WriteQueue;

pub(in crate::storage::maintenance::lifecycle::workspace_gate) struct Transport {
    pub(in crate::storage::maintenance::lifecycle::workspace_gate) binding: PublisherBinding,
    pub(in crate::storage::maintenance::lifecycle::workspace_gate) source: [FixedFileStamp; 4],
    pub(in crate::storage::maintenance::lifecycle::workspace_gate) commit: CommitFact,
    pub(in crate::storage::maintenance::lifecycle::workspace_gate) state: RemovalState,
    pub(in crate::storage::maintenance::lifecycle::workspace_gate) writes: WriteQueue,
    pub(in crate::storage::maintenance::lifecycle::workspace_gate) recovery_end: usize,
    pub(in crate::storage::maintenance::lifecycle::workspace_gate) remove_end: usize,
}
