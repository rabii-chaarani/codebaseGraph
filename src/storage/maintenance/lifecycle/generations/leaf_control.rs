use crate::error::NativeError;
use crate::storage::locks::{FixedFileStamp, RootedDirectory};
use crate::storage::maintenance::lifecycle::generation_gate::wire::fingerprint::digest;
use crate::storage::maintenance::lifecycle::generations::names::NAMES;
use {
    crate::storage::maintenance::lifecycle::generations::leaf_observation::read,
    crate::storage::maintenance::lifecycle::generations::leaf_observation::Observation,
};

pub(in crate::storage::maintenance::lifecycle::generations) fn control_leaf(
    directory: &RootedDirectory,
    index: usize,

    expected: &[u8],
) -> Result<Option<(FixedFileStamp, u64)>, NativeError> {
    let Observation {
        file: _file,
        stamp: before,
        length: len,
        hash,
    } = read(directory, NAMES[index])?;
    if len != expected.len() as u64 || hash != digest(expected) {
        return Ok(None);
    }
    Ok(Some((before, len)))
}
