use crate::storage::maintenance_generations::names::count::MAX_GENERATION_LEAVES;
use crate::storage::maintenance_generations::{proof_header, GENERATION_PROOF_BYTES};

pub(in crate::storage::maintenance_generations::leaf::resume) struct Request<'a> {
    pub(in crate::storage::maintenance_generations::leaf::resume) proof:
        &'a [u8; GENERATION_PROOF_BYTES],
    pub(in crate::storage::maintenance_generations::leaf::resume) selected: usize,
    pub(in crate::storage::maintenance_generations::leaf::resume) detached: Option<[u8; 73]>,
    pub(in crate::storage::maintenance_generations::leaf::resume) cancel: &'a dyn Fn() -> bool,
}

impl Request<'_> {
    pub(super) fn valid(&self) -> bool {
        self.selected < MAX_GENERATION_LEAVES && proof_header::valid(self.proof)
    }
}
