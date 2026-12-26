use super::{FileIdentity, OriginFacts, OriginScope, ReceiptBinding};

impl ReceiptBinding {
    pub(in crate::storage::maintenance::lifecycle::origin::artifact) fn new(
        scope: OriginScope,
        key: [u8; 32],
        directory: FileIdentity,
        receipt: FileIdentity,
    ) -> Self {
        Self {
            scope,
            key,
            directory,
            receipt,
        }
    }

    pub(in crate::storage::maintenance::lifecycle::origin::artifact) fn matches_frame(
        &self,
        index: usize,
        facts: &OriginFacts,
    ) -> bool {
        usize::from(facts.phase.number()) == index
            && facts.scope == self.scope
            && facts.key == self.key
            && facts.directory == self.directory
    }
}
