use crate::error::NativeError;
use crate::storage::locks::RootedDirectory;
use crate::storage::maintenance::collection::budget::MutationGrant;

use crate::storage::maintenance::lifecycle::generation_gate::receipts::origin::owner::OriginOwner;
use crate::storage::maintenance::lifecycle::generation_gate::retirement::grant::grant_error;
use crate::storage::maintenance::lifecycle::generation_gate::retirement::GenerationRetirementGate;
use crate::storage::maintenance::lifecycle::generation_gate::scratch::RemovalScratch;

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
