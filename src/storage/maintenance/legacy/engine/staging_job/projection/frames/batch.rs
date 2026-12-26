mod encode;

use super::super::super::super::staging::StagingProjectionBatch;
use super::{stream, FixedControlError, Projection};
use stream::LegacyFrameKind as Kind;

impl Projection<'_> {
    pub(in crate::storage::maintenance::legacy::engine::staging_job::projection) fn batch_frame(
        &self,
        batch: &StagingProjectionBatch,
    ) -> Result<stream::LegacyStreamAction, FixedControlError> {
        let kind = self
            .header
            .pending_kind()
            .unwrap_or_else(|| self.next_kind(batch));
        let mut bytes = [0; 3072];
        let len = encode::batch(batch, kind, &mut bytes)?;
        self.frame(kind, &bytes[..len])
    }

    fn next_kind(&self, batch: &StagingProjectionBatch) -> Kind {
        if self.header.awaits_checkpoint() {
            Kind::StagingCheckpoint
        } else if batch.certificate.is_some() {
            Kind::StagingPayload
        } else if batch.rows[0].is_some() {
            Kind::StagingRows
        } else {
            Kind::StagingCheckpoint
        }
    }
}
