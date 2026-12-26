mod key;

use super::super::super::super::Source;
use super::super::super::super::StagingRowWitness;
use super::{
    ByteSource, CleanupMemory, KeyEncoding, ReplayStagingCertificates, Span, StagingWitnesses,
    ValidationIssue,
};

impl<R: ReplayStagingCertificates + ?Sized> StagingWitnesses<'_, R> {
    pub(super) fn resolve_file<T>(
        &self,
        row: StagingRowWitness,
        field: Option<u8>,
        memory: &CleanupMemory,
        run: &mut impl FnMut(&dyn ByteSource, Span, KeyEncoding) -> Result<T, ValidationIssue>,
    ) -> Result<T, ValidationIssue> {
        let file = self.open_row(&row)?;
        let source = Source {
            file: &file,
            len: row.stamp.len(),
        };
        let projection = key::prepare(
            &source,
            &row,
            field,
            &self.root_id.0[..self.root_id.1],
            memory,
        )?;
        let result = projection.resolve(&source, run);
        row.stamp
            .recheck(&file)
            .map_err(|_| ValidationIssue::Schema)?;
        result
    }

    fn open_row(&self, row: &StagingRowWitness) -> Result<std::fs::File, ValidationIssue> {
        if row.parent != self.root.identity() {
            return Err(ValidationIssue::Schema);
        }
        let file = self
            .root
            .open_readonly_file(&row.name[..usize::from(row.name_len)])
            .map_err(|error| ValidationIssue::Io(error.kind()))?;
        row.stamp
            .recheck(&file)
            .map_err(|_| ValidationIssue::Schema)?;
        Ok(file)
    }
}
