use super::super::super::ValidationIssue;
use super::{emit::Emit, keys::StagingKey};
use crate::storage::maintenance::inspection::validation::WitnessEvent;

pub(super) fn seed(emit: &mut Emit<'_>) -> Result<(), ValidationIssue> {
    use StagingKey::{Empty as E, Known as K};
    emit_seed(emit, 3001, [K(2), K(0), K(4), E, K(0)])?;
    emit_seed(emit, 3002, [K(3), K(1), K(5), K(1), K(1)])?;
    emit_seed(emit, 3003, [K(8), K(6), K(2), K(3), E])
}

fn emit_seed(
    emit: &mut Emit<'_>,
    domain: u64,
    fields: [StagingKey; 5],
) -> Result<(), ValidationIssue> {
    emit(WitnessEvent {
        domain,
        native: false,
        ordinal: 0,
        fields: fields.map(Some),
    })
}
