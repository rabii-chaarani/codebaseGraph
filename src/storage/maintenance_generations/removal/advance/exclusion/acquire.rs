use crate::storage::locks::RootedDirectory;
use crate::storage::maintenance_admission::AdmissionError;
use crate::storage::maintenance_budget::MutationGrant;
use crate::storage::maintenance_generation_gate::retirement::admit_retirement_gate;
use crate::storage::maintenance_generations::admission_fault::admission_invalid;
use crate::storage::maintenance_generations::writer;

use super::super::PreparedGenerationRootRemoval;

use super::super::super::directory;
use super::Site;

impl Site {
    pub(in crate::storage::maintenance_generations::removal::advance) fn acquire(
        prepared: &PreparedGenerationRootRemoval,
        grant: &mut MutationGrant,
    ) -> Result<Self, AdmissionError> {
        // Reserve the entire job before acquiring any exclusion. The nested
        // transport consumes the reserved allowance through this child grant.
        if grant.remaining_entries() < prepared.effect_entries() {
            grant.take_entries(prepared.effect_entries())?;
        }
        grant.check_time()?;
        grant.take_entries(6)?;
        let origin = &prepared.records.origin;
        let root = RootedDirectory::open(&prepared.storage, origin.managed)?;
        let writer = writer::acquire(&root, origin.writer)?;
        let gate = admit_retirement_gate(&root, origin.owner(), &prepared.scratch, grant)
            .map_err(|_| admission_invalid())?;
        let directory = directory::open(
            &root,
            (&origin.generation, origin.generation_len),
            origin.directory,
        )?;
        Ok(Self {
            directory,
            gate,
            _writer: writer,
            root,
        })
    }
}
