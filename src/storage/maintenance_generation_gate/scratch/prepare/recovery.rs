use crate::error::NativeError;
use crate::storage::maintenance_controls::{CommitFact, RecoveryStep};
use crate::storage::maintenance_generation_gate::gate::view::select::facts;

use crate::storage::maintenance_generation_gate::scratch::prepare::frames::{
    source::Source, Selector, Slots,
};
use crate::storage::maintenance_generation_gate::scratch::RemovalScratch;

mod replay;

impl Source {
    pub(super) fn recovery_step(&self) -> RecoveryStep {
        facts::observe(
            &self.selector.image,
            self.slots.decoded,
            &self.binding.fact.nonce,
        )
    }
}

pub(super) fn stage(
    prepared: &mut RemovalScratch,
    selector: &Selector,
    slots: &mut Slots,
    step: RecoveryStep,
) -> Result<CommitFact, NativeError> {
    match step {
        RecoveryStep::Committed(current) => Ok(current),
        RecoveryStep::RewriteIntendedSlot(intent) | RecoveryStep::CommitIntendedSlot(intent) => {
            replay::stage(
                prepared,
                selector,
                slots,
                intent,
                matches!(step, RecoveryStep::RewriteIntendedSlot(_)),
            )
        }
        RecoveryStep::Unknown => Err(NativeError::InvalidInput(
            "generation_gate_recovery_unknown".into(),
        )),
    }
}
