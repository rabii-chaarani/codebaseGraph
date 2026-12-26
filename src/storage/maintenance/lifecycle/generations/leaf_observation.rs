use std::fs::File;

use crate::storage::layout::generation::file_evidence::stamp::stamp;
use crate::storage::locks::{FixedFileStamp, RootedDirectory};
use crate::storage::maintenance::lifecycle::origin::hash_payload;

use crate::error::NativeError;

pub(super) struct Observation {
    pub(super) file: File,
    pub(super) stamp: FixedFileStamp,
    pub(super) length: u64,
    pub(super) hash: [u8; 32],
}

pub(super) fn read(directory: &RootedDirectory, name: &[u8]) -> Result<Observation, NativeError> {
    let file = directory.open_readonly_file(name)?;
    let stamp = stamp(&file)?;
    let (length, hash) = hash_payload(&file)?;
    Ok(Observation {
        file,
        stamp,
        length,
        hash,
    })
}
