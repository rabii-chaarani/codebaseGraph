use super::super::{binding::Binding, record::Record};
use super::PreparedSourcePublication;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::lifecycle::controls::CommitFact;
use std::fs::File;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryBox,
    crate::storage::maintenance::collection::budget::MutationGrant,
};

/// The expected source and its complete next record travel together. A
/// prepared publisher must match all three values before applying its images.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::storage::maintenance::legacy::guard) struct SourceTransition {
    pub(super) binding: Binding,
    pub(super) before: CommitFact,
    pub(super) after: Record,
}

impl SourceTransition {
    pub(in crate::storage::maintenance::legacy::guard) fn new(
        binding: Binding,
        before: CommitFact,
        after: Record,
    ) -> Self {
        Self {
            binding,
            before,
            after,
        }
    }
}

impl PreparedSourcePublication {
    pub(in crate::storage) fn prepare(
        binding: Binding,
        before: CommitFact,
        after: Record,
        memory: &CleanupMemory,
    ) -> Result<MemoryBox<Self>, FixedControlError> {
        Self::prepare_transition(SourceTransition::new(binding, before, after), memory)
    }

    pub(in crate::storage) fn publish(
        &self,
        state: &File,
        binding: Binding,
        before: CommitFact,
        after: Record,
        grant: &mut MutationGrant,
    ) -> Result<CommitFact, FixedControlError> {
        self.publish_transition(state, SourceTransition::new(binding, before, after), grant)
    }
}
