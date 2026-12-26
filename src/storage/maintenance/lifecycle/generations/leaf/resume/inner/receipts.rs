use crate::storage::locks::{FixedFileStamp, RootedDirectory};
use crate::storage::maintenance::lifecycle::generations::inventory::evidence_error::EvidenceError;
use crate::storage::maintenance::lifecycle::generations::names::NAMES;
use crate::storage::maintenance::lifecycle::generations::proof::BoundProof;

use super::input::Request;

mod read;

pub(super) fn observe(
    directory: &RootedDirectory,
    request: &Request<'_>,
    proof: &BoundProof<'_>,
) -> Result<[Option<FixedFileStamp>; 2], EvidenceError> {
    let selected = request.selected;
    let detached = request.detached.is_some();
    let origin = read::read(
        directory,
        NAMES[12],
        proof.records.origin.receipt,
        proof.images.origin,
        selected == 13 || (selected == 12 && detached),
    )?;
    let final_record = read::read(
        directory,
        NAMES[13],
        proof.records.final_record.receipt,
        proof.images.final_record,
        selected == 13 && detached,
    )?;
    Ok([origin, final_record])
}
