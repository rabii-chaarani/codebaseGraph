use crate::storage::locks::FileIdentity;

use super::super::super::canonical_epoch::CanonicalEpochFrame;
use super::PreparedEpoch;

impl PreparedEpoch {
    pub(in crate::storage) fn frame(&self) -> CanonicalEpochFrame<'_> {
        CanonicalEpochFrame {
            paths: self.controls.borrow(&self.domain),
            expected: &self.expected,
            bytes: self.images.as_slice(),
            cohort: self.cohort,
            coordination_header: self.header,
        }
    }

    pub(in crate::storage) fn root_facts(
        &self,
    ) -> (FileIdentity, FileIdentity, [u8; 32], FileIdentity) {
        let record = &self.expected.record;
        (
            record.root,
            record.use_lock,
            record.use_incarnation,
            record.cohort,
        )
    }
}
