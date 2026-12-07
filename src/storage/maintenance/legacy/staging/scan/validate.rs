mod capture;
mod whole;

use super::super::{
    connector::validate_connector, CleanupMemory, RootedDirectory, StagingIssue,
    StagingPayloadCertificate, StagingPayloadKind, StagingRowWitness,
};

/// The caller stages each bounded row through its admitted private-stream transport.
pub(crate) fn validate_staging_payload(
    parent: &RootedDirectory,
    name: &[u8],
    source_context: [u8; 32],
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
    emit: &mut dyn FnMut(&StagingRowWitness) -> Result<(), StagingIssue>,
) -> Result<StagingPayloadCertificate, StagingIssue> {
    if cancel() {
        return Err(StagingIssue::Cancelled);
    }
    let draft = capture::Draft::open(parent, name, memory)?;
    let source = draft.source();
    if draft.row.profile.kind == StagingPayloadKind::Connector {
        return validate_connector(&source, draft.row, source_context, memory, cancel, emit);
    }
    whole::json(&source, draft.row, source_context, memory, cancel, emit)
}
