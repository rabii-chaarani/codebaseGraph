mod batch;
mod seal;

use super::{stream, FixedControlError, Projection};

impl Projection<'_> {
    fn frame(
        &self,
        kind: stream::LegacyFrameKind,
        bytes: &[u8],
    ) -> Result<stream::LegacyStreamAction, FixedControlError> {
        let frame = stream::LegacyStreamFrame::new(
            kind,
            self.original.context_digest(),
            self.header.sequence(),
            self.header.chain_digest(),
            bytes,
            self.memory,
        )?;
        Ok(if self.header.pending() {
            stream::LegacyStreamAction::FinishAppend(frame)
        } else {
            stream::LegacyStreamAction::BeginAppend(frame)
        })
    }
}
