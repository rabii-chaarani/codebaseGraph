use std::path::Path;

use super::super::super::input::Request;
use crate::storage::maintenance::collection::budget::CleanupMemory;
use crate::storage::maintenance::lifecycle::generations::leaf::failure::SelectionError;
use {
    crate::storage::maintenance::lifecycle::generations::preparation::site::require_generation,
    crate::storage::maintenance::lifecycle::generations::preparation::site::retired_root,
};

use super::super::super::{receipts, selected};
use super::{proof, Observation};

pub(in crate::storage::maintenance::lifecycle::generations::leaf::resume::inner::load) fn observe<
    'a,
>(
    paths: (&Path, &Path),
    request: &Request<'a>,
    memory: &CleanupMemory,
) -> Result<Observation<'a>, SelectionError> {
    let proof = proof::read(paths.1, request.proof, memory)?;
    let origin = &proof.records.origin;
    let identity = (&origin.generation, origin.generation_len);
    let (root, current) = retired_root(paths.0, origin.managed, identity)?;
    let directory = require_generation(&root, identity, origin.directory)?;
    let receipts = receipts::observe(&directory, request, &proof)?;
    let leaf = selected::observe(&root, &directory, request, &proof)?;
    Ok(Observation {
        proof,
        _root: root,
        _directory: directory,
        leaf,
        current,
        receipts,
    })
}
