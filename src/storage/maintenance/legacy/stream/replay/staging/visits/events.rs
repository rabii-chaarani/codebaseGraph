use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance::legacy::stream::protocol::position::StreamPosition;
use {
    crate::storage::maintenance::legacy::staging::StagingPayloadCertificate,
    crate::storage::maintenance::legacy::staging::StagingReplayEvent,
};
use {
    crate::storage::maintenance::legacy::stream::replay::staging::visits::rows,
    crate::storage::maintenance::legacy::stream::replay::staging::visits::Visits,
};

pub(super) fn replay(
    visits: &mut Visits<'_, '_>,
    boundary: StreamPosition,
    bytes: &[u8],
) -> Result<StreamPosition, FixedControlError> {
    let invalid = || FixedControlError::Invalid(FixedControlProblem::InvalidRecord);
    let cert = StagingPayloadCertificate::decode(bytes.try_into().map_err(|_| invalid())?)
        .map_err(|_| invalid())?;
    if cert.source_context != visits.source_digest {
        return Err(invalid());
    }
    visits.emit(StagingReplayEvent::Payload(cert))?;
    let next = rows::replay(visits, boundary)?;
    visits.emit(StagingReplayEvent::EndPayload)?;
    Ok(next)
}

impl Visits<'_, '_> {
    pub(super) fn emit(&mut self, event: StagingReplayEvent) -> Result<(), FixedControlError> {
        (self.emit)(event).map_err(|error| {
            self.consumer_error = Some(error);
            FixedControlError::Invalid(FixedControlProblem::InvalidRecord)
        })
    }
}
