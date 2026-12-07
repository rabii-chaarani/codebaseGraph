mod access;
mod decode;
mod encode;

use super::row::StagingRowWitness;
use crate::storage::maintenance::inspection::validation::Span;

pub(crate) const STAGING_CHECKPOINT_BYTES: usize = 768;
/// Row-boundary progress, never a completed payload certificate. The portable
/// chain is over committed fixed row records, not an opaque sha2 object image.
#[derive(Clone, Copy)]
pub(crate) struct StagingProjectionCheckpoint {
    pub(in crate::storage::maintenance::legacy::staging) row: StagingRowWitness,
    pub(in crate::storage::maintenance::legacy::staging) source_context: [u8; 32],
    pub(in crate::storage::maintenance::legacy::staging) next: u64,
    pub(in crate::storage::maintenance::legacy::staging) rows: u64,
    pub(in crate::storage::maintenance::legacy::staging) chain: [u8; 32],
    pub(in crate::storage::maintenance::legacy::staging) previous: [Span; 3],
    pub(in crate::storage::maintenance::legacy::staging) stage: u8,
}
