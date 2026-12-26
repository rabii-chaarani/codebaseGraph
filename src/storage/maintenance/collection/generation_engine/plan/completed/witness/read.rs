use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::CleanupMemory;
use {
    crate::storage::maintenance::lifecycle::admission::PreparedPrivateMetadata,
    crate::storage::maintenance::lifecycle::admission::RootOriginBinding,
};

use super::super::super::super::errors::changed;
use super::super::super::super::proof::{proof_origin, read_proof};
use super::super::record;
use super::VerifiedCompletion;

pub(in crate::storage::maintenance::collection::generation_engine::plan::completed) fn observe(
    metadata: &PreparedPrivateMetadata,
    scope: RootOriginBinding,
    memory: &CleanupMemory,
) -> Result<VerifiedCompletion, FixedControlError> {
    let bytes = metadata.payload().ok_or_else(changed)?;
    let record = record::decode(bytes, scope.incarnation)?;
    let proof = read_proof(metadata, record.proof_digest, memory)?;
    let origin = proof_origin(&proof)?;
    record::verify(
        &record,
        origin.managed,
        origin.directory,
        origin.scope,
        scope,
    )?;
    Ok(VerifiedCompletion {
        record,
        proof,
        generation: origin.generation,
        generation_len: origin.generation_len,
    })
}
