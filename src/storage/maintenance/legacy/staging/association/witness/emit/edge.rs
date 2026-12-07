use super::super::super::super::CleanupMemory;
use super::super::{ReplayStagingCertificates, StagingWitnesses};
use super::{RowEvent, StagingField, StagingKey, ValidationIssue};

impl<R: ReplayStagingCertificates + ?Sized> StagingWitnesses<'_, R> {
    pub(super) fn emit_edge(
        &self,
        event: &mut RowEvent<'_, '_>,
        memory: &CleanupMemory,
    ) -> Result<(), ValidationIssue> {
        use StagingField::{Empty as E, Field as F};
        let row = event.row;
        let domain = 1000 + u64::from(row.profile.table - 37) * 2;
        event.send(domain, true, [F(0), F(5), E, E, E])?;
        event.send(domain + 1, true, [F(0), F(6), E, E, E])?;
        let key = StagingKey::Field {
            row: *row,
            field: 2,
        };
        if row.profile.table == 39
            && (self.equals(key, b"repository_source_root", memory)?
                || self.equals(key, b"source_root_file", memory)?)
        {
            event.send(3003, true, [F(0), F(2), F(5), F(6), E])?;
        }
        Ok(())
    }
}
