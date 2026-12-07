use crate::storage::maintenance::inspection::validation::{
    JoinEvent, RawRowsMatch, ValidationIssue,
};

use super::{Input, ReplayEvents};

impl<S: ReplayEvents + ?Sized> Input<'_, S> {
    pub(in super::super) fn replay(
        &self,
        stats: &mut RawRowsMatch,
        mut emit: impl FnMut(JoinEvent) -> Result<(), ValidationIssue>,
    ) -> Result<(), ValidationIssue> {
        stats.pass()?;
        self.source.replay(self.memory, &mut |event| {
            stats.event()?;
            emit(event)
        })
    }
}
