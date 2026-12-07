use crate::storage::maintenance::lifecycle::generations::names::count::MAX_GENERATION_LEAVES;
use {
    crate::storage::maintenance::lifecycle::generations::proof_header,
    crate::storage::maintenance::lifecycle::generations::GENERATION_PROOF_BYTES,
};

pub(in crate::storage::maintenance::lifecycle::generations::leaf::resume) struct Request<'a> {
    pub(in crate::storage::maintenance::lifecycle::generations::leaf::resume) proof:
        &'a [u8; GENERATION_PROOF_BYTES],
    pub(in crate::storage::maintenance::lifecycle::generations::leaf::resume) selected: usize,
    pub(in crate::storage::maintenance::lifecycle::generations::leaf::resume) detached:
        Option<[u8; 73]>,
    pub(in crate::storage::maintenance::lifecycle::generations::leaf::resume) cancel:
        &'a dyn Fn() -> bool,
}

impl Request<'_> {
    pub(super) fn valid(&self) -> bool {
        self.selected < MAX_GENERATION_LEAVES && proof_header::valid(self.proof)
    }
}
