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
        for row in frame.bytes.as_chunks::<768>().0.iter() {
            let row = StagingRowWitness::decode(row)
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
