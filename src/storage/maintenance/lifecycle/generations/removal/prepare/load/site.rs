use crate::storage::locks::{FixedFileStamp, RootedDirectory};
use crate::storage::maintenance::lifecycle::generations::preparation::site::retired_root;
use crate::storage::maintenance::lifecycle::generations::proof::BoundProof;
use crate::storage::maintenance::lifecycle::generations::removal::prepare::failure::RootPreparationError;
use std::path::Path;
use {
    crate::storage::maintenance::lifecycle::generations::preparation::site::names,
    crate::storage::maintenance::lifecycle::generations::preparation::site::names::DirectoryObservation,
};

mod payloads;

pub(in crate::storage::maintenance::lifecycle::generations::removal::prepare) struct Site {
    pub(in crate::storage::maintenance::lifecycle::generations::removal::prepare) root:
        RootedDirectory,
    pub(in crate::storage::maintenance::lifecycle::generations::removal::prepare) current:
        FixedFileStamp,
}

pub(super) fn observe(
    storage: &Path,
    proof: &BoundProof<'_>,
) -> Result<Site, RootPreparationError> {
    let origin = &proof.records.origin;
    let (root, current) = retired_root(
        storage,
        origin.managed,
        (&origin.generation, origin.generation_len),
    )?;
    match names::observe(
        &root,
        (&origin.generation, origin.generation_len),
        origin.directory,
    )? {
        DirectoryObservation::Present(directory) => {
            payloads::require_absent(&directory, origin.directory)?
        }
        DirectoryObservation::Missing => {}
        DirectoryObservation::Replaced => return Err(RootPreparationError::Changed),
    }
    Ok(Site { root, current })
}
