use {
    crate::storage::maintenance::lifecycle::generation_gate::receipts::evidence::RemovalEvidence,
    crate::storage::maintenance::lifecycle::generation_gate::scratch::RemovalScratch,
};

use super::super::{exclusion::Site, GenerationRootOutcome};

mod result;
mod run;

pub(in crate::storage::maintenance::lifecycle::generations::removal::advance) struct Completion<
    'a,
    F,
> {
    site: &'a Site,
    evidence: RemovalEvidence<'a>,
    scratch: &'a mut RemovalScratch,
    completed: &'a mut F,
    removed: Option<GenerationRootOutcome>,
}
