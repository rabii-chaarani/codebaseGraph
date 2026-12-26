use super::super::source_observation::accepted_source_observation;
use super::PreparedLegacyScope;
use crate::storage::locks::{encode_coordination_incarnation, FixedControlError};
use crate::storage::maintenance::collection::budget::CleanupMemory;
use crate::storage::maintenance::legacy::bootstrap::existing_coordination_nonce;

pub(super) fn refresh(
    prepared: &mut PreparedLegacyScope,
    memory: &CleanupMemory,
) -> Result<(), FixedControlError> {
    let observed_job =
        accepted_source_observation(&prepared.location.root, &prepared.paths.controls, memory)?
            .map(|accepted| accepted.1.job)
            .unwrap_or(prepared.captured.job);
    prepared.captured.nonce = existing_coordination_nonce(&prepared.paths.controls[0])?
        .unwrap_or(prepared.captured.nonce);
    prepared.captured.owner_nonce = existing_coordination_nonce(&prepared.paths.controls[2])?
        .unwrap_or(prepared.captured.owner_nonce);
    let use_nonce = existing_coordination_nonce(&prepared.paths.root_use)?.unwrap_or(observed_job);
    prepared.coordination = [
        encode_coordination_incarnation(prepared.captured.nonce),
        encode_coordination_incarnation(prepared.captured.owner_nonce),
        encode_coordination_incarnation(use_nonce),
    ];
    Ok(())
}
