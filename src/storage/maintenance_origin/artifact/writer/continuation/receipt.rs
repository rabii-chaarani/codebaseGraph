mod frame;

use super::super::super::super::super::locks::RootedDirectory;
use super::super::super::{files::stable::stamp, OriginFacts, FRAME, ORIGIN_NAME};
use crate::error::NativeError;
use std::fs::File;
use std::io::{Seek, SeekFrom};

pub(super) fn reopen(directory: &RootedDirectory, facts: OriginFacts) -> Result<File, NativeError> {
    let mut file = directory.open_existing(ORIGIN_NAME)?;
    let before = stamp(&file)?;
    let frames = u64::from(facts.phase.number()) + 1;
    if before.identity() != facts.receipt || before.len() != frames * FRAME as u64 {
        return Err(NativeError::InvalidInput(
            "artifact_origin_receipt_changed".into(),
        ));
    }
    frame::verify(&mut file, before, facts, frames - 1)?;
    file.seek(SeekFrom::End(0))?;
    Ok(file)
}
