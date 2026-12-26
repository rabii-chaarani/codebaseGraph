use super::{
    CleanupMemory, ReplayStagingCertificates, RowEvent, StagingField, StagingKey, StagingWitnesses,
    ValidationIssue,
};

impl<R: ReplayStagingCertificates + ?Sized> StagingWitnesses<'_, R> {
    pub(super) fn emit_file(
        &self,
        event: &mut RowEvent<'_, '_>,
        memory: &CleanupMemory,
    ) -> Result<(), ValidationIssue> {
        use StagingField::{Empty as E, Field as F, Known as K};
        let key = StagingKey::Field {
            row: *event.row,
            field: 2,
        };
        if !self.equals(key, b"file", memory)? {
            return Err(ValidationIssue::Schema);
        }
        event.send(2000, true, [F(3), E, E, E, E])?;
        event.send(
            3003,
            false,
            [StagingField::FileSupportId, K(7), K(3), F(0), E],
        )
    }
}
