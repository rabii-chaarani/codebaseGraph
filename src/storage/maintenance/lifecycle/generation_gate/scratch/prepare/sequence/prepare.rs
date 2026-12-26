use crate::error::NativeError;
use crate::storage::maintenance::lifecycle::controls::RecoveryStep;
use crate::storage::maintenance::lifecycle::generation_gate::scratch::prepare::frames::source::Source;
use crate::storage::maintenance::lifecycle::generation_gate::scratch::prepare::recovery;
use crate::storage::maintenance::lifecycle::generation_gate::scratch::RemovalScratch;

pub(in crate::storage::maintenance::lifecycle::generation_gate::scratch::prepare) fn prepare(
    prepared: &mut RemovalScratch,
    source: &mut Source,
    step: RecoveryStep,
) -> Result<(), NativeError> {
    let current = recovery::stage(prepared, &source.selector, &mut source.slots, step)?;
    super::stage(prepared, &source.slots, current)
}
