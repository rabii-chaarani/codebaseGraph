use super::super::super::super::{CleanupMemory, StagingPayloadKind};
use super::super::{ReplayStagingCertificates, StagingWitnesses};
use super::{Emit, RowEvent, StagingRowWitness, ValidationIssue};

impl<R: ReplayStagingCertificates + ?Sized> StagingWitnesses<'_, R> {
    pub(in crate::storage::maintenance::legacy::staging::association::witness) fn emit_row(
        &self,
        row: &StagingRowWitness,
        memory: &CleanupMemory,
        emit: &mut Emit<'_>,
    ) -> Result<(), ValidationIssue> {
        let mut event = RowEvent { row, emit };
        if row.profile.kind == StagingPayloadKind::Connector {
            return event.connector();
        }
        event.declaration()?;
        if row.profile.kind == StagingPayloadKind::Edge {
            super::edge::emit_edge(self, &mut event, memory)
        } else {
            self.emit_node(&mut event, memory)
        }
    }
}
