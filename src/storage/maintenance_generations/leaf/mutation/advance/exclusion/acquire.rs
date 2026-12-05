use std::path::Path;

use crate::storage::locks::RootedDirectory;
use crate::storage::maintenance_admission::AdmissionError;
use crate::storage::maintenance_budget::MutationGrant;
use crate::storage::maintenance_generation_gate::files::generation::open_generation;
use crate::storage::maintenance_generations::admission_fault::admission_invalid;
use crate::storage::maintenance_generations::inventory::GenerationInventory;
use crate::storage::maintenance_generations::writer;

use super::{controls, LockedGeneration};

impl LockedGeneration {
    pub(in crate::storage::maintenance_generations::leaf::mutation::advance) fn acquire(
        path: &Path,
        inventory: &GenerationInventory,
        grant: &mut MutationGrant,
    ) -> Result<Self, AdmissionError> {
        let root = RootedDirectory::open(path, inventory.managed)?;
        grant.check_time()?;
        let writer = writer::acquire(&root, inventory.receipts.origin.writer)?;
        grant.check_time()?;
        let directory = open_generation(&root, &inventory.generation_id, inventory.generation_len)
            .map_err(|_| admission_invalid())?;
        if directory.identity() != inventory.directory {
            return Err(admission_invalid());
        }
        let held = controls::acquire(
            &directory,
            [
                inventory.receipts.origin.lease,
                inventory.receipts.origin.family,
                inventory.receipts.origin.resource,
            ],
            grant,
        )?;
        Ok(Self {
            held,
            directory,
            _writer: writer,
            root,
        })
    }
}
