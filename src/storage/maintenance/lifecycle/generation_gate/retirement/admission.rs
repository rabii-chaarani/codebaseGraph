use crate::{
    error::NativeError,
    storage::{
        locks::RootedDirectory,
        maintenance::{
            collection::budget::MutationGrant,
            lifecycle::generation_gate::{
                receipts::origin::owner::OriginOwner,
                retirement::{grant::grant_error, GenerationRetirementGate},
                scratch::RemovalScratch,
            },
        },
    },
};

mod lock;

pub(crate) fn admit_retirement_gate(
    root: &RootedDirectory,
    owner: OriginOwner,
    scratch: &RemovalScratch,
    grant: &mut MutationGrant,
) -> Result<GenerationRetirementGate, NativeError> {
    grant.take_entries(9).map_err(grant_error)?;
    scratch.recheck(root)?;
    let binding = scratch.binding;
    if !owner.matches(binding.managed, binding.parent, binding.writer) {
        return Err(NativeError::InvalidInput(
            "generation_gate_origin_mismatch".into(),
        ));
    }
    let lock = lock::verified(root, binding.gate, &scratch.gate_header)?;
    scratch.recheck(root)?;
    Ok(GenerationRetirementGate {
        _lock: lock,
        binding,
    })
}
