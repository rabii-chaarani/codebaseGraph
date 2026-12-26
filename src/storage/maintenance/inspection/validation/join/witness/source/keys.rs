use crate::storage::maintenance::inspection::validation::{ValidationIssue, WitnessEvent};

use super::{Input, ReplayWitnesses};
use std::cmp::Ordering;

impl<R: ReplayWitnesses + ?Sized> Input<'_, R> {
    pub(in super::super) fn hash(
        &self,
        event: WitnessEvent<R::Key>,
    ) -> Result<[u8; 32], ValidationIssue> {
        let key = event.fields[0].ok_or(ValidationIssue::Schema)?;
        self.replay.hash(key, event.domain, self.memory)
    }

    pub(in super::super) fn order(
        &self,
        left: (u64, R::Key),
        right: (u64, R::Key),
    ) -> Result<Ordering, ValidationIssue> {
        if left.0 != right.0 {
            return Ok(left.0.cmp(&right.0));
        }
        self.replay.compare(left.1, right.1, self.memory)
    }

    pub(in super::super) fn equal(
        &self,
        left: R::Key,
        right: R::Key,
    ) -> Result<bool, ValidationIssue> {
        Ok(self.replay.compare(left, right, self.memory)? == Ordering::Equal)
    }

    pub(in super::super) fn empty(&self, key: R::Key) -> Result<bool, ValidationIssue> {
        self.replay.empty(key, self.memory)
    }
}
