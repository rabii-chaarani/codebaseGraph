use crate::storage::locks::FixedFileStamp;
use crate::storage::maintenance_controls::{CommitFact, PublisherBinding};

use super::super::record::RemovalState;
use super::queue::WriteQueue;

pub(in crate::storage::maintenance_workspace_gate) struct Transport {
    pub(in crate::storage::maintenance_workspace_gate) binding: PublisherBinding,
    pub(in crate::storage::maintenance_workspace_gate) source: [FixedFileStamp; 4],
    pub(in crate::storage::maintenance_workspace_gate) commit: CommitFact,
    pub(in crate::storage::maintenance_workspace_gate) state: RemovalState,
    pub(in crate::storage::maintenance_workspace_gate) writes: WriteQueue,
    pub(in crate::storage::maintenance_workspace_gate) recovery_end: usize,
    pub(in crate::storage::maintenance_workspace_gate) remove_end: usize,
}
