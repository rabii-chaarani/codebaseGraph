use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance_legacy_staging::{StagingPayloadCertificate, StagingReplayEvent};
use crate::storage::maintenance_legacy_stream::protocol::frame::view::link::FrameLink;
use crate::storage::maintenance_legacy_stream::protocol::position::StreamPosition;
use crate::storage::maintenance_legacy_stream::replay::staging::visits::{rows, Visits};

pub(super) fn replay(
    visits: &mut Visits<'_, '_>,
    offset: u64,
    link: FrameLink,
    bytes: &[u8],
) -> Result<(), FixedControlError> {
    let invalid = || FixedControlError::Invalid(FixedControlProblem::InvalidRecord);
    let cert = StagingPayloadCertificate::decode(bytes.try_into().map_err(|_| invalid())?)
        .map_err(|_| invalid())?;
    if cert.source_context != visits.replay.header.identity.source.digest() {
        return Err(invalid());
    }
    visits.emit(StagingReplayEvent::Payload(cert))?;
    let boundary = StreamPosition {
        offset,
        sequence: link.sequence,
        digest: link.previous,
    };
    let next = rows::replay(visits, boundary)?;
    visits.emit(StagingReplayEvent::EndPayload)?;
    visits.start = next;
    visits.start.advance(link)
}

impl Visits<'_, '_> {
    pub(super) fn emit(&mut self, event: StagingReplayEvent) -> Result<(), FixedControlError> {
        (self.emit)(event).map_err(|error| {
            self.consumer_error = Some(error);
            FixedControlError::Invalid(FixedControlProblem::InvalidRecord)
        })
    }
}
