use crate::storage::maintenance::inspection::validation::{
    RawRowsMatch, ValidationIssue, WitnessEvent,
};

use super::{Input, ReplayWitnesses};

impl<R: ReplayWitnesses + ?Sized> Input<'_, R> {
    pub(in super::super) fn each(
        &self,
        stats: &mut RawRowsMatch,
        mut emit: impl FnMut(WitnessEvent<R::Key>) -> Result<(), ValidationIssue>,
    ) -> Result<(), ValidationIssue> {
        stats.pass()?;
        self.replay.replay(self.memory, &mut |event| {
            stats.event()?;
            emit(event)
        })
    }
}
