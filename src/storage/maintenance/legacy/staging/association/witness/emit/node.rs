mod file;

use super::super::super::super::CleanupMemory;
use super::super::{ReplayStagingCertificates, StagingWitnesses};
use super::{RowEvent, StagingField, StagingKey, ValidationIssue};

impl<R: ReplayStagingCertificates + ?Sized> StagingWitnesses<'_, R> {
    pub(super) fn emit_node(
        &self,
        event: &mut RowEvent<'_, '_>,
        memory: &CleanupMemory,
    ) -> Result<(), ValidationIssue> {
        use StagingField::{Empty as E, Field as F};
        let row = event.row;
        let known = [F(0), F(1), F(2), F(3), F(4)];
        match row.profile.table {
            26 => return event.send(3001, true, known),
            31 => return event.send(3002, true, known),
            15 => self.emit_file(event, memory)?,
            _ => {}
        }
        if !self.equals(
            StagingKey::Field {
                row: *row,
                field: 3,
            },
            b"",
            memory,
        )? {
            event.send(2000, false, [F(3), E, E, E, E])?;
        }
        Ok(())
    }
}
