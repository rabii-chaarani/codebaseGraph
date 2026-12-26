mod field;
mod known;

use super::super::super::{ByteSource, CleanupMemory, Span, ValidationIssue};
use super::{keys::StagingKey, ReplayStagingCertificates, StagingWitnesses};
use crate::storage::maintenance::inspection::validation::KeyEncoding;

impl<R: ReplayStagingCertificates + ?Sized> StagingWitnesses<'_, R> {
    pub(super) fn resolve<T>(
        &self,
        key: StagingKey,
        memory: &CleanupMemory,
        run: &mut impl FnMut(&dyn ByteSource, Span, KeyEncoding) -> Result<T, ValidationIssue>,
    ) -> Result<T, ValidationIssue> {
        match key {
            StagingKey::Empty => known::resolved(b"", run),
            StagingKey::Known(index) => known::resolved(self.known(index)?, run),
            StagingKey::Field { row, field } => self.resolve_file(row, Some(field), memory, run),
            StagingKey::FileSupportId(row) => self.resolve_file(row, None, memory, run),
        }
    }
}
