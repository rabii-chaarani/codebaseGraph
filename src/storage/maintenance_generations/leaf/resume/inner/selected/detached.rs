use crate::storage::locks::{FixedFileStamp, RootedDirectory};
use crate::storage::maintenance_generation_gate::files::recheck::recheck;
use crate::storage::maintenance_generations::inventory::payload_error::PayloadError;
use crate::storage::maintenance_generations::leaf_observation::{read, Observation};
use crate::storage::maintenance_generations::proof::BoundProof;

pub(super) fn verify(
    root: &RootedDirectory,
    name: &[u8],
    index: usize,
    proof: &BoundProof<'_>,
) -> Result<(FixedFileStamp, u64), PayloadError> {
    let Observation {
        file,
        stamp: before,
        length: byte_len,
        hash,
    } = read(root, name)?;
    let (wanted_id, wanted_len, wanted_hash) =
        proof.leaf(index).ok_or(PayloadError::MissingBinding)?;
    if before.identity() != wanted_id || byte_len != wanted_len || hash != wanted_hash {
        return Err(PayloadError::StampMismatch);
    }
    recheck(before, &file)?;
    Ok((before, byte_len))
}
