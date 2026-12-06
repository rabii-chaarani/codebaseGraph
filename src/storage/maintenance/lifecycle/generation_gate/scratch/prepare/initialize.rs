use crate::error::NativeError;
use crate::storage::locks::RootedDirectory;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryBox,
};

use crate::storage::maintenance::lifecycle::generation_gate::receipts::evidence::RemovalEvidence;
use crate::storage::maintenance::lifecycle::generation_gate::scratch::RemovalScratch;

use super::{allocation, budget, frames::source::Source, sequence};

impl RemovalScratch {
    pub(crate) fn new(
        root: &RootedDirectory,
        evidence: RemovalEvidence<'_>,
        memory: &CleanupMemory,
    ) -> Result<MemoryBox<Self>, NativeError> {
        let _temporary = budget::reserve(memory)?;
        let mut source = Source::read(root, evidence.records.origin.owner())?;
        let recovery = source.recovery_step();
        let mut prepared = allocation::allocate(&source, evidence, memory)?;
        sequence::prepare(&mut prepared, &mut source, recovery)?;
        source.recheck(root)?;
        Ok(prepared)
    }
}
