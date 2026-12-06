use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance::legacy::staging::StagingAssociation;
use crate::storage::maintenance::legacy::stream::replay::LegacyStreamReplay;

impl LegacyStreamReplay<'_> {
    /// Reads only the seal from an already authenticated, complete private
    /// prefix. The caller must additionally verify rooted source custody and
    /// exact certificate membership before constructing an effect capability.
    pub(crate) fn staging_seal(&self) -> Result<Option<StagingAssociation>, FixedControlError> {
        if !self.state.identity.is_staging() || self.state.checkpoint.len != 512 {
            return Ok(None);
        }
        self.scan_committed(self.memory, &mut |_, _, _| Ok(()))?;
        let frame = self.read_checkpoint()?;
        if !frame.kind.is_seal() || frame.link().context != self.state.identity.context {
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
        if seal.source_context() != self.state.identity.source.digest() {
            return Err(FixedControlError::Invalid(
                FixedControlProblem::InvalidRecord,
            ));
        }
        Ok(Some(seal))
    }
}
