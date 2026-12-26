use super::super::super::{extend_chain, CleanupMemory, RootedDirectory, Source};
use super::super::{chunk::Chunks, StagingIssue, StagingRowWitness};
use super::{frame, Segment};

impl Segment {
    pub(in crate::storage::maintenance::legacy::staging::replay) fn row(
        &mut self,
        row: StagingRowWitness,
        chunks: &mut Chunks,
        root: &RootedDirectory,
        memory: &CleanupMemory,
        emit: &mut dyn FnMut(&StagingRowWitness) -> Result<(), StagingIssue>,
    ) -> Result<(), StagingIssue> {
        let bytes = frame::encode(self.address(), self.ordinal, &row)?;
        let source = Source {
            file: &self.file,
            len: row.stamp.len(),
        };
        chunks.order(root, &row, &source, memory)?;
        chunks.record_row(row);
        extend_chain(&mut self.chain, &bytes);
        emit(&row)?;
        self.ordinal = self.ordinal.checked_add(1).ok_or(StagingIssue::Unknown)?;
        Ok(())
    }
}
