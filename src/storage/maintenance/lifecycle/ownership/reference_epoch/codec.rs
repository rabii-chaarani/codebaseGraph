use std::path::Path;

use crate::error::NativeError;

use super::super::{ReferenceEpoch, REFERENCE_EPOCH_FILE};

mod decode;
mod encode;
mod file;

pub(in crate::storage::maintenance::lifecycle::ownership) use encode::encode_reference_epoch;

pub(in crate::storage::maintenance::lifecycle::ownership) fn read_reference_epoch(
    root: &Path,
) -> Result<ReferenceEpoch, NativeError> {
    let path = root.join(REFERENCE_EPOCH_FILE);
    let (file, identity) = file::open(&path)?;
    let bytes = file::read(&file)?;
    let record = decode::record(&path, identity, &bytes)?;
    Ok(ReferenceEpoch {
        file: identity,
        record,
    })
}
