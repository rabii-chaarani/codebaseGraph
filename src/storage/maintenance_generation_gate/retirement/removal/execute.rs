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
        let records = evidence.records;
        verify::scope(
            self.binding.managed,
            root,
            directory,
            (records.origin.directory, records.final_record.directory),
            scratch,
            grant,
            || scratch.matches_removal(evidence),
        )?;
        controls::remove(root, directory, records, scratch, grant)?;
        directory::remove(
            self.binding.generations,
            root,
            directory,
            &evidence.records.origin.generation,
            evidence.records.origin.generation_len,
            evidence.records.origin.directory,
            grant,
        )
    }
}
