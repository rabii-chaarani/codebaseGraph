mod checkpoint;

use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance_legacy_association::SelectedBackupAssociationState;
use crate::storage::maintenance_legacy_stream::association::state::AssociationTransportState;
use crate::storage::maintenance_legacy_stream::{
    protocol::header::record::LegacyStreamHeader, step::CommittedLegacyStreamStep,
};

/// Acknowledge a warm producer cursor only after the exact mutation returns.
pub(crate) fn finish_association_source_step(
    state: &mut SelectedBackupAssociationState,
    result: CommittedLegacyStreamStep,
) -> Result<(), FixedControlError> {
    let invalid = || FixedControlError::Invalid(FixedControlProblem::InvalidRecord);
    let transport = state.transport.as_mut().ok_or_else(invalid)?;
    match result {
        CommittedLegacyStreamStep::Checkpoint { header, ack } => {
            require_same(transport, &header)?;
            checkpoint::acknowledge(transport, state.job.as_mut(), ack)
        }
        CommittedLegacyStreamStep::Reset => {
            transport.reset_complete = true;
            Ok(())
        }
        CommittedLegacyStreamStep::Intent(header)
        | CommittedLegacyStreamStep::Data(header)
        | CommittedLegacyStreamStep::Done(header) => require_same(transport, &header),
    }
}

fn require_same(
    transport: &AssociationTransportState,
    header: &LegacyStreamHeader,
) -> Result<(), FixedControlError> {
    if header.identity.context != transport.context
        || header.identity.source.digest() != transport.source.digest()
    {
        return Err(FixedControlError::Invalid(
            FixedControlProblem::InvalidRecord,
        ));
    }
    Ok(())
}
