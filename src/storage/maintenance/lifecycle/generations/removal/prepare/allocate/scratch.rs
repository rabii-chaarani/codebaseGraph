use crate::storage::{
    locks::RootedDirectory,
    maintenance::{
        collection::budget::{CleanupMemory, MemoryBox},
        lifecycle::{
            admission::PreparedScopedInvalidation,
            generation_gate::{
                receipts::closed::ClosedReceipts, scratch::RemovalScratch,
                wire::fingerprint::digest,
            },
            generations::{
                preparation::boxes::boxed_generation_invalidation,
                removal::prepare::failure::RootPreparationError,
            },
            ownership::ReferenceDomain,
        },
    },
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
