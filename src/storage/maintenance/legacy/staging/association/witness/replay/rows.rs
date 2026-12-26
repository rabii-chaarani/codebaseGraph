use super::super::super::super::{replay_checked, StagingIssue};
use super::super::seeds::seed;
use super::{
    errors, CleanupMemory, ReplayStagingCertificates, StagingKey, StagingWitnesses,
    ValidationIssue, WitnessEvent,
};

impl<R: ReplayStagingCertificates + ?Sized> StagingWitnesses<'_, R> {
    pub(super) fn replay_rows(
        &self,
        memory: &CleanupMemory,
        emit: &mut dyn FnMut(WitnessEvent<StagingKey>) -> Result<(), ValidationIssue>,
    ) -> Result<(), ValidationIssue> {
        let _floor = memory.reserve(std::mem::size_of::<StagingKey>() * 20 + 32768)?;
        seed(emit)?;
        let summary = replay_checked(
            self.root,
            self.context,
            self.replay,
            memory,
            self.cancel,
            &mut |row| self.emit_row(row, memory, emit).map_err(StagingIssue::from),
        )
        .map_err(errors::validation)?;
        if summary != self.summary {
            return Err(ValidationIssue::Schema);
        }
        Ok(())
    }
}
