use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance::legacy::stream::protocol::frame::view::payload::FramePayload;
use crate::storage::maintenance::legacy::stream::replay::staging::visits::Visits;
use {
    crate::storage::maintenance::legacy::staging::StagingReplayEvent,
    crate::storage::maintenance::legacy::staging::StagingRowWitness,
};

pub(super) fn rows(
    visits: &mut Visits<'_, '_>,
    frame: FramePayload<'_>,
) -> Result<(), FixedControlError> {
    if frame.kind.is_staging_rows() {
        for row in frame.bytes.chunks_exact(768) {
            let row = StagingRowWitness::decode(row.try_into().unwrap())
                .map_err(|_| FixedControlError::Invalid(FixedControlProblem::InvalidRecord))?;
            visits.emit(StagingReplayEvent::Row(row))?;
        }
        return Ok(());
    }
    if frame.kind.is_staging_checkpoint() {
        Ok(())
    } else {
        Err(FixedControlError::Invalid(
            FixedControlProblem::InvalidRecord,
        ))
    }
}
