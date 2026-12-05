use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance_legacy_staging::StagingAssociation;
use crate::storage::maintenance_legacy_stream::protocol::frame::record::LegacyStreamFrame;
use crate::storage::maintenance_legacy_stream::replay::LegacyStreamReplay;

impl LegacyStreamReplay<'_> {
    /// Reads only the seal from an already authenticated, complete private
    /// prefix. The caller must additionally verify rooted source custody and
    /// exact certificate membership before constructing an effect capability.
    pub(crate) fn staging_seal(&self) -> Result<Option<StagingAssociation>, FixedControlError> {
        if !self.header.identity.is_staging() || self.header.checkpoint.len != 512 {
            return Ok(None);
        }
        self.scan_committed(self.memory, &mut |_, _, _| Ok(()))?;
        let frame = LegacyStreamFrame::read(
            self.metadata,
            self.header.checkpoint.offset,
            self.header.extent.committed.offset,
            self.memory,
        )?;
        if !frame.kind.is_seal() || frame.context != self.header.identity.context {
            return Err(FixedControlError::Invalid(
                FixedControlProblem::InvalidRecord,
            ));
        }
        let seal = StagingAssociation::decode(
            frame
                .payload()
                .try_into()
                .map_err(|_| FixedControlError::Invalid(FixedControlProblem::InvalidRecord))?,
        )
        .map_err(|_| FixedControlError::Invalid(FixedControlProblem::InvalidRecord))?;
        if seal.source_context() != self.header.identity.source.digest() {
            return Err(FixedControlError::Invalid(
                FixedControlProblem::InvalidRecord,
            ));
        }
        Ok(Some(seal))
    }
}
