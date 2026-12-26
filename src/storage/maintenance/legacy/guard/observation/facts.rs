use super::super::{binding::Binding, record::Record};
use crate::storage::locks::FixedFileStamp;
use crate::storage::maintenance::lifecycle::controls::CommitFact;

#[derive(Clone, Copy)]
pub(in crate::storage) struct Observation {
    pub(in crate::storage) binding: Binding,
    pub(in crate::storage) record: Record,
    pub(in crate::storage) commit: CommitFact,
    pub(in crate::storage) state_stamp: FixedFileStamp,
    pub(in crate::storage) pending: bool,
}

/// These stamps belong to the matching root, state, gate and owner read
/// together. The caller rechecks the held state and gate after reading slots.
pub(super) struct BoundState {
    pub(super) binding: Binding,
    pub(super) stamps: super::custody::stamps::Stamps,
}
