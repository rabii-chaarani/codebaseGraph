use crate::storage::locks::RootedDirectory;
use crate::storage::maintenance::lifecycle::admission::PreparedScopedInvalidation;
use crate::storage::maintenance::lifecycle::generations::preparation::boxes::boxed_generation_invalidation;
use crate::storage::maintenance::lifecycle::generations::removal::prepare::failure::RootPreparationError;
use crate::storage::maintenance::lifecycle::ownership::ReferenceDomain;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryBox,
};
use {
    crate::storage::maintenance::lifecycle::generation_gate::receipts::closed::ClosedReceipts,
    crate::storage::maintenance::lifecycle::generation_gate::scratch::RemovalScratch,
    crate::storage::maintenance::lifecycle::generation_gate::wire::fingerprint::digest,
};

pub(super) struct PreparedScratch {
    pub(super) scoped: MemoryBox<PreparedScopedInvalidation>,
    pub(super) proof_digest: [u8; 32],
    pub(super) scratch: MemoryBox<RemovalScratch>,
}

pub(super) fn build(
    root: &RootedDirectory,
    domain: &ReferenceDomain,
    records: &ClosedReceipts,
    proof: &[u8],
    memory: &CleanupMemory,
) -> Result<PreparedScratch, RootPreparationError> {
    let scoped = boxed_generation_invalidation(domain, memory)?;
    let proof_digest = digest(proof);
    let evidence = records.removal(proof_digest);
    let scratch = RemovalScratch::new(root, evidence, memory)?;
    Ok(PreparedScratch {
        scoped,
        proof_digest,
        scratch,
    })
}
