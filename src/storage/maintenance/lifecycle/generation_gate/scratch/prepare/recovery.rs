use crate::error::NativeError;
use crate::storage::maintenance::lifecycle::generation_gate::gate::view::select::facts;
use {
    crate::storage::maintenance::lifecycle::controls::CommitFact,
    crate::storage::maintenance::lifecycle::controls::RecoveryStep,
};

use crate::storage::maintenance::lifecycle::generation_gate::scratch::RemovalScratch;
use {
    crate::storage::maintenance::lifecycle::generation_gate::scratch::prepare::frames::source::Source,
    crate::storage::maintenance::lifecycle::generation_gate::scratch::prepare::frames::Selector,
    crate::storage::maintenance::lifecycle::generation_gate::scratch::prepare::frames::Slots,
};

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
