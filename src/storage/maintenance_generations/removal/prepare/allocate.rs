use crate::storage::maintenance_budget::{CleanupMemory, MemoryBox};
use crate::storage::maintenance_generation_gate::receipts::closed::ClosedReceipts;
use crate::storage::maintenance_generations::preparation::target::Preparation;
use crate::storage::maintenance_generations::removal::prepare::failure::RootPreparationError;
use crate::storage::maintenance_ownership::ReferenceDomain;

use super::super::PreparedGenerationRootRemoval;
use super::load::site::Site;

mod scratch;

pub(super) fn prepared(
    domain: &ReferenceDomain,
    prepared: Preparation,
    site: Site,
    records: ClosedReceipts,
    proof: &[u8],
    memory: &CleanupMemory,
) -> Result<MemoryBox<PreparedGenerationRootRemoval>, RootPreparationError> {
    let scratch::PreparedScratch {
        scoped,
        proof_digest,
        scratch,
    } = scratch::build(&site.root, domain, &records, proof, memory)?;
    MemoryBox::new(
        PreparedGenerationRootRemoval {
            binding: prepared.binding,
            scoped,
            storage: prepared.storage,
            records,
            current: site.current,
            proof_digest,
            scratch,
            _floor: prepared.floor,
        },
        memory,
    )
    .map_err(|_| RootPreparationError::ResourceLimit)
}
