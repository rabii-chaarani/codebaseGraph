mod access;
mod account;
mod chunk;
mod segment;
pub(super) mod summary;

use super::{StagingIssue, StagingPayloadCertificate, StagingRowWitness};
pub(super) use access::replay_checked;

#[derive(Clone, Copy)]
pub(crate) enum StagingReplayEvent {
    Payload(StagingPayloadCertificate),
    Row(StagingRowWitness),
    EndPayload,
}
/// Replay ONLY complete durably committed payload segments. A segment starts
/// with its final fixed certificate, followed by its exact row records. A
/// partially appended segment is never a Payload event.
pub(crate) trait ReplayStagingCertificates {
    fn replay(
        &self,
        emit: &mut dyn FnMut(StagingReplayEvent) -> Result<(), StagingIssue>,
    ) -> Result<(), StagingIssue>;
}
