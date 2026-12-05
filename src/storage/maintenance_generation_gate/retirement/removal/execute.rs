use crate::error::NativeError;
use crate::storage::locks::RootedDirectory;
use crate::storage::maintenance_budget::MutationGrant;

use crate::storage::maintenance_generation_gate::receipts::evidence::RemovalEvidence;
use crate::storage::maintenance_generation_gate::retirement::{
    GenerationRetirementGate, RemovedGeneration,
};
use crate::storage::maintenance_generation_gate::scratch::RemovalScratch;

use super::{controls, directory, verify};

impl GenerationRetirementGate {
    pub(crate) fn remove_closed_root(
        &self,
        root: &RootedDirectory,
        directory: &RootedDirectory,
        evidence: RemovalEvidence<'_>,
        scratch: &mut RemovalScratch,
        grant: &mut MutationGrant,
    ) -> Result<RemovedGeneration, NativeError> {
        verify::scope(
            self.binding.managed,
            root,
            directory,
            evidence,
            scratch,
            grant,
        )?;
        controls::remove(root, directory, evidence, scratch, grant)?;
        directory::remove(
            self.binding.generations,
            root,
            directory,
            &evidence.origin.generation,
            evidence.origin.generation_len,
            evidence.origin.directory,
            grant,
        )
    }
}
