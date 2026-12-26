use crate::error::NativeError;
use crate::storage::locks::{FileIdentity, RootedDirectory};
use crate::storage::maintenance::lifecycle::generation_gate::gate::binding::GateBinding;
use crate::storage::maintenance::lifecycle::generation_gate::receipts::origin::owner::OriginOwner;

pub(super) fn scope(
    root: &RootedDirectory,
    fact: &GateBinding,
    id: FileIdentity,
    owner: OriginOwner,
) -> Result<(), NativeError> {
    if !owner.matches(fact.managed, fact.parent, fact.writer)
        || fact.binding != id
        || root.open_directory_readonly(b"generations")?.identity() != fact.generations
    {
        return Err(NativeError::InvalidInput(
            "generation_gate_origin_mismatch".into(),
        ));
    }
    Ok(())
}
